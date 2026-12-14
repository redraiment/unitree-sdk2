//! 对应 `example/state_machine/main.cpp`：阻尼 / 站立 / 用户控制三态整机示例。
//!
//! 上游用 `state_machine.hpp` 的三态机、`robot_interface.hpp` 的关节接口与
//! `user_controller.hpp` 的示例控制器组成完整流水线：
//!
//! - `R2` 按下 → 站立（PD 增益按 `pd_ratio` 逐步爬升，`R1` 可回退）
//! - `A` 按下 → 用户控制（`pd_ratio` 超过 0.95 后才允许进入）
//! - `L2` + `B` 同时按住 → 阻尼停机
//!
//! 本示例保留同一状态机与控制律，把上游的两条线程（2 ms 写指令、`dt` 控制）
//! 合并为单条异步循环：每 2 ms 发布一帧底层指令，控制步按 `dt` 执行。
//!
//! 用法：`cargo run --features go2 --bin state_machine -- [--param <目录>]`
//! 未指定 `--param` 时读取 `providers/unitree_sdk2/example/state_machine/params`。

use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use unitree_sdk2::protocol::idl::go2::LowCmd;
use unitree_sdk2::protocol::idl::go2::LowState;
use unitree_sdk2::protocol::remote::Joystick;
use unitree_sdk2::robot::go2::low_level::low_cmd_publisher;
use unitree_sdk2::robot::go2::low_level::low_command;
use unitree_sdk2::robot::go2::low_level::low_state_subscription;
use unitree_sdk2::transport::ChannelFactory;

/// 示例需要读写本地文件，错误类型统一包装为动态错误。
type AnyResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// 上游 `PosStopF` / `VelStopF`：保持 kp、kd 为零时关节进入柔性停止。
const POS_STOP_F: f32 = 2.146E+9;
const VEL_STOP_F: f32 = 16000.0;
const MOTOR_COUNT: usize = 12;
const CONTROL_PERIOD: Duration = Duration::from_millis(2);

#[derive(serde::Deserialize)]
struct Params {
    dt: f32,
    kp: f32,
    kd: f32,
    init_pos: Vec<f32>,
}

/// 三态机，阈值与步长沿用上游 `SimpleStateMachine`。
struct StateMachine {
    state: State,
    pd_ratio: f32,
    delta_pd: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Damping,
    Stand,
    Ctrl,
}

impl StateMachine {
    fn new() -> Self {
        Self {
            state: State::Stand,
            pd_ratio: 0.1,
            delta_pd: 0.005,
        }
    }

    fn stop(&mut self) {
        self.state = State::Damping;
        self.pd_ratio = 0.0;
    }

    fn stand(&mut self) -> bool {
        match self.state {
            State::Damping | State::Ctrl => {
                self.state = State::Stand;
                true
            }
            State::Stand => false,
        }
    }

    fn ctrl(&mut self) -> bool {
        if self.state == State::Stand && self.pd_ratio > 0.95 {
            self.state = State::Ctrl;
            true
        } else {
            false
        }
    }

    fn standing(&mut self, up: bool) {
        if self.state == State::Stand {
            self.pd_ratio += if up { self.delta_pd } else { -self.delta_pd };
            self.pd_ratio = self.pd_ratio.clamp(0.0, 1.0);
        }
    }
}

/// 单腿 6 个关节、共 12 个关节的期望值与机器人观测。
struct RobotInterface {
    cmd: LowCmd,
    jpos: [f32; MOTOR_COUNT],
    jvel: [f32; MOTOR_COUNT],
    jpos_des: [f32; MOTOR_COUNT],
    jvel_des: [f32; MOTOR_COUNT],
    kp: [f32; MOTOR_COUNT],
    kd: [f32; MOTOR_COUNT],
    tau_ff: [f32; MOTOR_COUNT],
    projected_gravity: [f32; 3],
}

impl RobotInterface {
    fn new(init_pos: &[f32]) -> Self {
        let mut command = low_command();
        for motor in &mut command.motor_cmd {
            motor.q = POS_STOP_F;
            motor.dq = VEL_STOP_F;
            motor.kp = 0.0;
            motor.kd = 0.0;
            motor.tau = 0.0;
        }
        Self {
            cmd: command,
            jpos: [0.0; MOTOR_COUNT],
            jvel: [0.0; MOTOR_COUNT],
            jpos_des: to_array(init_pos),
            jvel_des: [0.0; MOTOR_COUNT],
            kp: [0.0; MOTOR_COUNT],
            kd: [0.0; MOTOR_COUNT],
            tau_ff: [0.0; MOTOR_COUNT],
            projected_gravity: [0.0, 0.0, -1.0],
        }
    }

    /// 读取 IMU 与 12 个腿部关节，并按四元数计算重力投影。
    fn update(&mut self, state: &LowState) {
        let imu = &state.imu_state;
        let quat = imu.quaternion;
        let (w, x, y, z) = (-quat[0], quat[1], quat[2], quat[3]);
        self.projected_gravity[0] = -2.0 * (x * z + w * y);
        self.projected_gravity[1] = -2.0 * (y * z - w * x);
        self.projected_gravity[2] = -(w * w - x * x - y * y + z * z);
        for index in 0..MOTOR_COUNT {
            let motor = &state.motor_state[index];
            self.jpos[index] = motor.q;
            self.jvel[index] = motor.dq;
        }
    }

    /// 把期望值写回底层指令，CRC 由发布器在写入前统一补齐。
    fn flush(&mut self) {
        for index in 0..MOTOR_COUNT {
            let motor = &mut self.cmd.motor_cmd[index];
            motor.q = self.jpos_des[index];
            motor.dq = self.jvel_des[index];
            motor.kp = self.kp[index];
            motor.kd = self.kd[index];
            motor.tau = self.tau_ff[index];
        }
    }
}

fn to_array(values: &[f32]) -> [f32; MOTOR_COUNT] {
    let mut array = [0.0; MOTOR_COUNT];
    for (slot, value) in array.iter_mut().zip(values.iter().copied()) {
        *slot = value;
    }
    array
}

fn millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis())
}

#[tokio::main]
async fn main() -> AnyResult<()> {
    let mut params_folder = PathBuf::from("providers/unitree_sdk2/example/state_machine/params");
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--param"
            && let Some(value) = arguments.next()
        {
            params_folder = PathBuf::from(value);
        }
    }

    let params = load_params(&params_folder)?;
    let log_file = create_log(&params_folder)?;

    let factory = ChannelFactory::new(0).await?;
    let mut publisher = low_cmd_publisher(&factory).await?;
    let mut state = low_state_subscription(&factory).await?;
    state.wait_for_connection().await?;

    let mut robot = RobotInterface::new(&params.init_pos);
    let mut machine = StateMachine::new();
    let mut controller = Controller::new(&params);
    let mut log_file = log_file;
    damping(&mut robot, &params.init_pos);
    println!("Start!");
    println!("Press R2 to stand, A to take over, L2 + B to stop.");

    let control_ticks = ((params.dt / 0.002).round() as u32).max(1);
    let mut ticks = 0_u32;
    loop {
        tokio::time::sleep(CONTROL_PERIOD).await;
        state.update_joystick();
        let joystick = state.remote.joystick.clone();
        robot.update(&state.message());

        if ticks.is_multiple_of(control_ticks) {
            update_state_machine(
                &mut machine,
                &mut robot,
                &mut controller,
                &joystick,
                &params,
            );
            control_step(
                &mut machine,
                &mut robot,
                &mut controller,
                &joystick,
                &params,
            );
            robot.flush();
            if machine.state == State::Ctrl && robot.projected_gravity[2] > 0.0 {
                // 机器人倾倒后立即回到阻尼，避免继续下发站立指令。
                machine.stop();
            }
            write_log(&mut log_file, &controller, &robot);
        }

        publisher.publish().await?;
        ticks = ticks.wrapping_add(1);
    }
}

fn update_state_machine(
    machine: &mut StateMachine,
    robot: &mut RobotInterface,
    controller: &mut Controller,
    joystick: &Joystick,
    params: &Params,
) {
    if joystick.rt.state.on_pressed && machine.stand() {
        stand_callback(robot, controller, machine, params);
    }
    if joystick.a.state.on_pressed && machine.ctrl() {
        ctrl_callback(robot, controller, machine, joystick, params);
    }
    if joystick.lt.state.pressed && joystick.b.state.pressed {
        machine.stop();
    }
}

fn control_step(
    machine: &mut StateMachine,
    robot: &mut RobotInterface,
    controller: &mut Controller,
    joystick: &Joystick,
    params: &Params,
) {
    match machine.state {
        State::Stand => standing(machine, robot, controller, joystick, params),
        State::Damping => damping(robot, &controller.init_pos),
        State::Ctrl => {
            user_control_step(robot, controller, joystick, true);
            // 与上游一致的终止条件：整机倾倒即退出用户控制。
            if robot.projected_gravity[2] > 0.0 {
                machine.stop();
            }
        }
    }
}

fn stand_callback(
    robot: &mut RobotInterface,
    controller: &Controller,
    machine: &StateMachine,
    params: &Params,
) {
    robot.jpos_des = controller.init_pos;
    robot.jvel_des = [0.0; MOTOR_COUNT];
    robot.kp = [params.kp * machine.pd_ratio; MOTOR_COUNT];
    robot.kd = [params.kd * machine.pd_ratio; MOTOR_COUNT];
    robot.tau_ff = [0.0; MOTOR_COUNT];
}

fn ctrl_callback(
    robot: &mut RobotInterface,
    controller: &mut Controller,
    _machine: &StateMachine,
    joystick: &Joystick,
    params: &Params,
) {
    controller.update_input(robot, joystick);
    controller.calculate();
    robot.jpos_des = controller.init_pos;
    robot.jvel_des = [0.0; MOTOR_COUNT];
    robot.kp = [params.kp; MOTOR_COUNT];
    robot.kd = [params.kd; MOTOR_COUNT];
    robot.tau_ff = [0.0; MOTOR_COUNT];
}

fn damping(robot: &mut RobotInterface, init_pos: &[f32]) {
    robot.jpos_des = to_array(init_pos);
    robot.jvel_des = [0.0; MOTOR_COUNT];
    robot.kp = [0.0; MOTOR_COUNT];
    robot.kd = [2.0; MOTOR_COUNT];
    robot.tau_ff = [0.0; MOTOR_COUNT];
}

fn standing(
    machine: &mut StateMachine,
    robot: &mut RobotInterface,
    controller: &mut Controller,
    joystick: &Joystick,
    params: &Params,
) {
    if joystick.rt.state.pressed {
        machine.standing(true);
    }
    if joystick.rb.state.pressed {
        machine.standing(false);
    }

    user_control_step(robot, controller, joystick, false);
    robot.kp = [params.kp * machine.pd_ratio; MOTOR_COUNT];
    robot.kd = [params.kd * machine.pd_ratio; MOTOR_COUNT];
}

fn user_control_step(
    robot: &mut RobotInterface,
    controller: &mut Controller,
    joystick: &Joystick,
    send: bool,
) {
    controller.update_input(robot, joystick);
    controller.calculate();
    if send {
        robot.jpos_des = controller.jpos_des;
    }
}

/// 上游 `ExampleUserController`：记录手柄与关节状态，期望位置固定为初始站立姿态。
struct Controller {
    init_pos: [f32; MOTOR_COUNT],
    jpos_des: [f32; MOTOR_COUNT],
    command: [f32; 3],
    jpos_processed: [f32; MOTOR_COUNT],
    jvel_processed: [f32; MOTOR_COUNT],
}

impl Controller {
    fn new(params: &Params) -> Self {
        Self {
            init_pos: to_array(&params.init_pos),
            jpos_des: to_array(&params.init_pos),
            command: [0.0; 3],
            jpos_processed: [0.0; MOTOR_COUNT],
            jvel_processed: [0.0; MOTOR_COUNT],
        }
    }

    fn update_input(&mut self, robot: &RobotInterface, joystick: &Joystick) {
        self.command[0] = joystick.ly.data;
        self.command[1] = -joystick.lx.data;
        self.command[2] = -joystick.rx.data;
        for index in 0..MOTOR_COUNT {
            self.jpos_processed[index] = robot.jpos[index] - self.init_pos[index];
            self.jvel_processed[index] = robot.jvel[index] / 2.0;
        }
    }

    fn calculate(&mut self) {
        self.jpos_des = self.init_pos;
    }
}

fn load_params(folder: &Path) -> AnyResult<Params> {
    let path = folder.join("params.json");
    println!("Read params from: {}", path.display());
    let text = fs::read_to_string(&path)?;
    let params: Params = serde_json::from_str(&text)?;
    Ok(params)
}

fn create_log(folder: &Path) -> AnyResult<fs::File> {
    let root = Path::new("logs").join(millis().to_string());
    fs::create_dir_all(&root)?;
    fs::write(
        root.join("cfg.txt"),
        format!("param_folder: {}\n", folder.display()),
    )?;
    Ok(fs::File::create(root.join("log.txt"))?)
}

fn write_log(file: &mut fs::File, controller: &Controller, robot: &RobotInterface) {
    let mut line = String::new();
    for value in controller.command {
        line.push_str(&format!("{value} "));
    }
    for value in controller.jpos_processed {
        line.push_str(&format!("{value} "));
    }
    for value in controller.jvel_processed {
        line.push_str(&format!("{value} "));
    }
    for value in robot.jpos_des {
        line.push_str(&format!("{value} "));
    }
    line.push('\n');
    let _ = file.write_all(line.as_bytes());
}
