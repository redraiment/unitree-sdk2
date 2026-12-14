//! 对应 `example/h1/low_level/h1_2_ankle_track.cpp`：H1-2 踝关节 cos/sin 轨迹跟踪与实测打印。
//!
//! 与 `h1_low_level_27dof` 的差别：
//! - 踝关节走 `cos`/`sin` 轨迹（pitch 用 cos、roll 用 sin，左右 roll 反相），幅度 0.25 rad；
//! - 每拍打印一行 8 列 CSV：`L_P_des,L_P_m,L_R_des,L_R_m,R_P_des,R_R_m,R_R_des,R_R_m`，
//!   可直接重定向到文件做跟踪误差分析；
//! - 踝关节单独使用 kp=80 / kd=1，其余关节 kp 为 100（i<13）或 50，kd 恒为 1。
//!
//! 用法：`cargo run --features h1 --bin h1_2_ankle_track > track.csv`

use std::time::Duration;
use unitree_sdk2::Result;
#[cfg(feature = "g1")]
use unitree_sdk2::robot::g1::motion_switcher::MotionSwitcherClient;
#[cfg(all(feature = "h1", not(feature = "g1"), not(feature = "h2")))]
use unitree_sdk2::robot::h1::motion_switcher::MotionSwitcherClient;
#[cfg(all(feature = "h2", not(feature = "g1")))]
use unitree_sdk2::robot::h2::motion_switcher::MotionSwitcherClient;
#[cfg(all(
    feature = "r1",
    not(feature = "g1"),
    not(feature = "h2"),
    not(feature = "h1")
))]
use unitree_sdk2::robot::r1::motion_switcher::MotionSwitcherClient;
#[path = "shared/hg_low_level.rs"]
mod hg_low_level;

use hg_low_level::low_cmd_publisher;
use hg_low_level::low_state_subscription;
use unitree_sdk2::transport::ChannelFactory;

/// H1 的电机数量（27 自由度版本）。
const NUM_MOTOR: usize = 27;

const CONTROL_DT: f64 = 0.002;
const DURATION: f64 = 3.0;

const LEFT_ANKLE_PITCH: usize = 4;
const LEFT_ANKLE_ROLL: usize = 5;
const RIGHT_ANKLE_PITCH: usize = 10;
const RIGHT_ANKLE_ROLL: usize = 11;

const MAX_PITCH: f64 = 0.25;
const MAX_ROLL: f64 = 0.25;
const ANKLE_KP: f32 = 80.0;
const ANKLE_KD: f32 = 1.0;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    // 低层示例要求运动服务已释放占用。
    let switcher = MotionSwitcherClient::connect(&factory).await?;
    switcher.transport().set_timeout(Duration::from_secs(5));
    let mut mode = switcher.check_mode().await?;
    while !mode.name.is_empty() {
        if switcher.release_mode().await.is_err() {
            println!("Failed to switch to Release Mode");
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
        mode = switcher.check_mode().await?;
    }

    let mut publisher = low_cmd_publisher(&factory).await?;
    let mut state = low_state_subscription(&factory).await?;
    state.wait_for_connection().await?;

    let mut time = 0.0_f64;
    println!("# L_P_des,L_P_meas,L_R_des,L_R_meas,R_P_des,R_P_meas,R_R_des,R_R_meas");

    loop {
        let low_state = state.message();
        publisher.message.mode_pr = 0;
        publisher.message.mode_machine = low_state.mode_machine;

        for (joint, command) in publisher
            .message
            .motor_cmd
            .iter_mut()
            .take(NUM_MOTOR)
            .enumerate()
        {
            command.mode = 1;
            command.tau = 0.0;
            command.q = 0.0;
            command.dq = 0.0;
            command.kp = if joint < 13 { 100.0 } else { 50.0 };
            command.kd = 1.0;
        }

        time += CONTROL_DT;
        if time < DURATION {
            // 阶段一：从当前姿态线性收敛到零位。
            let ratio = (time / DURATION).clamp(0.0, 1.0) as f32;
            for (joint, command) in publisher
                .message
                .motor_cmd
                .iter_mut()
                .take(NUM_MOTOR)
                .enumerate()
            {
                command.q = (1.0 - ratio) * low_state.motor_state[joint].q;
            }
        } else {
            // 阶段二：踝关节 PR 轨迹跟踪（pitch=cos，roll=sin，左右 roll 反相）。
            let t = time - DURATION;
            let phase = 2.0 * std::f64::consts::PI * t;
            let left_pitch = MAX_PITCH * phase.cos();
            let left_roll = MAX_ROLL * phase.sin();
            let right_pitch = MAX_PITCH * phase.cos();
            let right_roll = -MAX_ROLL * phase.sin();

            for (joint, target) in [
                (LEFT_ANKLE_PITCH, left_pitch),
                (LEFT_ANKLE_ROLL, left_roll),
                (RIGHT_ANKLE_PITCH, right_pitch),
                (RIGHT_ANKLE_ROLL, right_roll),
            ] {
                let command = &mut publisher.message.motor_cmd[joint];
                command.q = target as f32;
                command.dq = 0.0;
                command.kp = ANKLE_KP;
                command.kd = ANKLE_KD;
                command.tau = 0.0;
            }

            println!(
                "{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
                left_pitch,
                low_state.motor_state[LEFT_ANKLE_PITCH].q,
                left_roll,
                low_state.motor_state[LEFT_ANKLE_ROLL].q,
                right_pitch,
                low_state.motor_state[RIGHT_ANKLE_PITCH].q,
                right_roll,
                low_state.motor_state[RIGHT_ANKLE_ROLL].q
            );
        }

        publisher.publish().await?;
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}
