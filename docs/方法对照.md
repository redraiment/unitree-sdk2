# 方法对照

本文逐方法对照上游 C++（权威）、Python（辅助）与 Rust 的公开接口。上游版本由 `providers/` 子模块 gitlink 固定，见 [`THIRD-PARTY-NOTICES.md`](../THIRD-PARTY-NOTICES.md)。

## 一、阅读约定

- **C++ 列**：`类::方法`，只列客户端公开业务方法；构造函数 `Init` 一并列出，因为 Rust 用 `connect` 替代。
- **Python 列**：`类.方法`；`—` 表示该 Python 客户端没有此方法。
- **Rust 列**：`Struct::fn` 的 `fn` 部分，统一 snake_case；结构体与模块的完整路径在每个客户端标题下给出。
- **命名规则**：`PascalCase` → `snake_case`，缩写连续大写按词边界拆分（`GetFsmId` → `get_fsm_id`，`EnableArmSDK` → `enable_arm_sdk`）。
- **特殊标识符**：C++ `Move` 与 Rust 关键字冲突，使用原始标识符 `r#move`；`Init` → `connect`；`Del` → `delete`。
- **重载**：C++ 同名重载合并为一行，在备注列说明对应的 Rust 方法。

Rust 入口示例：

```rust
use unitree_sdk2::robot::g1::loco::LocoClient;
use unitree_sdk2::robot::g1::motion_switcher::MotionSwitcherClient;
```

所有客户端都先 `connect(&factory)` 取得默认实现，也可用 `new(rpc)` 注入自定义 `ClientTransport`。

## 二、基础客户端与传输

### 1. RPC 客户端

| 能力 | C++ | Python | Rust |
| --- | --- | --- | --- |
| 客户端基类 | `unitree::robot::Client` | `ClientBase` | `RpcClient` |
| 连接并注册 API | `Client(name)` + `RegistApi` | `ClientBase.__init__` + 子类注册 | `RpcClient::connect(factory, service, version, api_ids)` |
| 文本调用 | `Client::Call(apiId, parameter, data)` | `_CallBase` | `RpcClient::call` / `request` |
| 只发不等回复 | `Client::Call`（无 data 重载） | `_CallNoReplyBase` | `RpcClient::notify` |
| 二进制调用 | `Client::Call(apiId, vector, data)` | `_CallBinaryBase` | `RpcClient::call_binary` |
| 文本 + 二进制 | `Client::Call(apiId, parameter, binary)` | `_CallRequestWithParamAndBinBase` | `RpcClient::call_with_binary` |
| 超时 | `Client::SetTimeout` | `ClientBase.SetTimeout` | `RpcClient::set_timeout` |
| 服务版本 | `Client::GetServerApiVersion` | 子类 `GetServerApiVersion` | `RpcClient::server_api_version` |
| Noop | `Client::Noop` | `ClientBase.Noop` | `RpcClient::noop` |
| 租约 ID | `Client::GetLeaseId` | `ClientBase.GetLeaseId` | `RpcClient::lease_id` |
| 等待租约生效 | `Client::WaitLeaseApplied` | — | `RpcClient::wait_lease_applied` |

### 2. 租约

| 能力 | C++ | Python | Rust |
| --- | --- | --- | --- |
| 租约上下文 | `LeaseContext` | `LeaseContext` | `LeaseContext` |
| 申请/续期 | `LeaseClient::Init` | `LeaseClient.Init` | `LeaseClient::connect` |
| 等待生效 | `WaitApplied` | `WaitApplied` | `wait_applied` |
| 当前 ID | `GetId` | `GetId` | `id` |
| 是否已生效 | `Applied` | `Applied` | `applied` |
| 停止续期 | 析构 | 析构 | `close` |

### 3. DDS 通道

| 能力 | C++ | Python | Rust |
| --- | --- | --- | --- |
| 通道工厂 | `unitree::robot::ChannelFactory` | `ChannelFactory` | `transport::ChannelFactory` |
| 发布者 | `ChannelPublisher<T>` | `ChannelPublisher` | `ChannelPublisher<T>` |
| 订阅者 | `ChannelSubscriber<T>` | `ChannelSubscriber` | `ChannelSubscriber<T>` |
| 回调订阅 | `SetDataHandler` | `SetDataHandler` | `subscription(...).callback` / `Subscription` |
| 低层状态订阅 | 示例中直接建 `ChannelSubscriber<LowState_>` | 同左 | `g1::low_level::low_state_subscription` 等型号辅助函数 |
| 低层命令发布 | 直接建 `ChannelPublisher<LowCmd_>` | 同左 | `low_cmd_publisher` + `MessagePublisher::publish` |
| 遥控帧解码 | `unitree::common::UnitreeJoystick` | `Joystick` | `protocol::remote::{RemoteData, RemoteTracker, Joystick}` |

## 三、逐客户端对照

#### a2 Sport

- C++：`a2/sport/sport_client.hpp` 中的 `SportClient`
- Python：`a2/sport/sport_client.py` 中的 `SportClient`
- Rust：`unitree_sdk2::robot::a2::sport::SportClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `Damp` | `SportClient.Damp` | `damp` |  |
| `BalanceStand` | `SportClient.BalanceStand` | `balance_stand` |  |
| `StopMove` | `SportClient.StopMove` | `stop_move` |  |
| `StandUp` | `SportClient.StandUp` | `stand_up` |  |
| `StandDown` | `SportClient.StandDown` | `stand_down` |  |
| `RecoveryStand` | `SportClient.RecoveryStand` | `recovery_stand` |  |
| `Euler` | `SportClient.Euler` | `euler` |  |
| `Move` | `SportClient.Move` | `r#move` | Rust 关键字冲突，使用原始标识符 |
| `SwitchGait` | `SportClient.SwitchGait` | `switch_gait` |  |
| `BodyHeight` | `SportClient.BodyHeight` | `body_height` |  |
| `SpeedLevel` | `SportClient.SpeedLevel` | `speed_level` |  |
| `BodyPosition` | `SportClient.BodyPosition` | `body_position` |  |
| `LeftSideGait` | `SportClient.LeftSideGait` | `left_side_gait` |  |
| `RightSideGait` | `SportClient.RightSideGait` | `right_side_gait` |  |
| `HandStand` | `SportClient.HandStand` | `hand_stand` |  |
| `BipedStand` | `SportClient.BipedStand` | `biped_stand` |  |
| `FrontFlip` | `SportClient.FrontFlip` | `front_flip` |  |
| `BackFlip` | `SportClient.BackFlip` | `back_flip` |  |
| `ResetEstimator` | — | `reset_estimator` |  |
| `Trajectory` | — | `trajectory` |  |
| `SetAutoRecovery` | `SportClient.SetAutoRecovery` | `set_auto_recovery` |  |

#### as2 Sport

- C++：`as2/sport/sport_client.hpp` 中的 `SportClient`
- Python：`as2/sport/sport_client.py` 中的 `SportClient`
- Rust：`unitree_sdk2::robot::as2::sport::SportClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `Damp` | `SportClient.Damp` | `damp` |  |
| `BalanceStand` | `SportClient.BalanceStand` | `balance_stand` |  |
| `StopMove` | `SportClient.StopMove` | `stop_move` |  |
| `StandUp` | `SportClient.StandUp` | `stand_up` |  |
| `StandDown` | `SportClient.StandDown` | `stand_down` |  |
| `RecoveryStand` | `SportClient.RecoveryStand` | `recovery_stand` |  |
| `Euler` | `SportClient.Euler` | `euler` |  |
| `Move` | `SportClient.Move` | `r#move` | Rust 关键字冲突，使用原始标识符 |
| `SwitchGait` | `SportClient.SwitchGait` | `switch_gait` |  |
| `BodyHeight` | `SportClient.BodyHeight` | `body_height` |  |
| `SpeedLevel` | `SportClient.SpeedLevel` | `speed_level` |  |
| `BodyPosition` | `SportClient.BodyPosition` | `body_position` |  |
| `LeftSideGait` | `SportClient.LeftSideGait` | `left_side_gait` |  |
| `RightSideGait` | `SportClient.RightSideGait` | `right_side_gait` |  |
| `HandStand` | `SportClient.HandStand` | `hand_stand` |  |
| `BipedStand` | `SportClient.BipedStand` | `biped_stand` |  |
| `FrontFlip` | `SportClient.FrontFlip` | `front_flip` |  |
| `BackFlip` | `SportClient.BackFlip` | `back_flip` |  |
| `Greeting` | — | `greeting` |  |
| `Heart` | — | `heart` |  |
| `Content` | — | `content` |  |
| `Dance1` | — | `dance1` |  |
| `Dance2` | — | `dance2` |  |
| `Handshake` | — | `handshake` |  |
| `Stretch` | — | `stretch` |  |
| `Sit` | — | `sit` |  |
| `FrontJump` | — | `front_jump` |  |
| `PushUp` | — | `push_up` |  |
| `UpJump` | — | `up_jump` |  |
| `SetAutoRecovery` | `SportClient.SetAutoRecovery` | `set_auto_recovery` |  |
| `SwitchJoystick` | `SportClient.SwitchJoystick` | `switch_joystick` |  |

#### b2 Sport

- C++：`b2/sport/sport_client.hpp` 中的 `SportClient`
- Python：`b2/sport/sport_client.py` 中的 `SportClient`
- Rust：`unitree_sdk2::robot::b2::sport::SportClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `Damp` | `SportClient.Damp` | `damp` |  |
| `BalanceStand` | `SportClient.BalanceStand` | `balance_stand` |  |
| `StopMove` | `SportClient.StopMove` | `stop_move` |  |
| `StandUp` | `SportClient.StandUp` | `stand_up` |  |
| `StandDown` | `SportClient.StandDown` | `stand_down` |  |
| `RecoveryStand` | `SportClient.RecoveryStand` | `recovery_stand` |  |
| `Move` | `SportClient.Move` | `r#move` | Rust 关键字冲突，使用原始标识符 |
| `SwitchGait` | `SportClient.SwitchGait` | `switch_gait` |  |
| `BodyHeight` | `SportClient.BodyHeight` | `body_height` |  |
| `SpeedLevel` | `SportClient.SpeedLevel` | `speed_level` |  |
| `TrajectoryFollow` | `SportClient.TrajectoryFollow` | `trajectory_follow` |  |
| `ContinuousGait` | `SportClient.ContinuousGait` | `continuous_gait` |  |
| `MoveToPos` | `SportClient.MoveToPos` | `move_to_pos` |  |
| `SwitchMoveMode` | `SportClient.SwitchMoveMode` | `switch_move_mode` |  |
| `VisionWalk` | `SportClient.VisionWalk` | `vision_walk` |  |
| `HandStand` | `SportClient.HandStand` | `hand_stand` |  |
| `AutoRecoverySet` | `SportClient.AutoRecoverySet` | `auto_recovery_set` |  |
| `FreeWalk` | `SportClient.FreeWalk` | `free_walk` |  |
| `ClassicWalk` | `SportClient.ClassicWalk` | `classic_walk` |  |
| `FastWalk` | `SportClient.FastWalk` | `fast_walk` |  |
| `Euler` | — | `euler` |  |
| `FreeHeight` | — | `free_height` |  |
| `GaitHeight` | — | `gait_height` |  |

Python 独有：`FreeEuler`。

#### go2 Sport

- C++：`go2/sport/sport_client.hpp` 中的 `SportClient`
- Python：`go2/sport/sport_client.py` 中的 `SportClient`
- Rust：`unitree_sdk2::robot::go2::sport::SportClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `Damp` | `SportClient.Damp` | `damp` |  |
| `BalanceStand` | `SportClient.BalanceStand` | `balance_stand` |  |
| `StopMove` | `SportClient.StopMove` | `stop_move` |  |
| `StandUp` | `SportClient.StandUp` | `stand_up` |  |
| `StandDown` | `SportClient.StandDown` | `stand_down` |  |
| `RecoveryStand` | `SportClient.RecoveryStand` | `recovery_stand` |  |
| `Euler` | `SportClient.Euler` | `euler` |  |
| `Move` | `SportClient.Move` | `r#move` | Rust 关键字冲突，使用原始标识符 |
| `Sit` | `SportClient.Sit` | `sit` |  |
| `RiseSit` | `SportClient.RiseSit` | `rise_sit` |  |
| `SpeedLevel` | `SportClient.SpeedLevel` | `speed_level` |  |
| `Hello` | `SportClient.Hello` | `hello` |  |
| `Stretch` | `SportClient.Stretch` | `stretch` |  |
| `SwitchJoystick` | `SportClient.SwitchJoystick` | `switch_joystick` |  |
| `Content` | `SportClient.Content` | `content` |  |
| `Heart` | `SportClient.Heart` | `heart` |  |
| `Pose` | `SportClient.Pose` | `pose` |  |
| `Scrape` | `SportClient.Scrape` | `scrape` |  |
| `FrontFlip` | `SportClient.FrontFlip` | `front_flip` |  |
| `FrontJump` | `SportClient.FrontJump` | `front_jump` |  |
| `FrontPounce` | `SportClient.FrontPounce` | `front_pounce` |  |
| `Dance1` | `SportClient.Dance1` | `dance1` |  |
| `Dance2` | `SportClient.Dance2` | `dance2` |  |
| `LeftFlip` | `SportClient.LeftFlip` | `left_flip` |  |
| `BackFlip` | `SportClient.BackFlip` | `back_flip` |  |
| `HandStand` | `SportClient.HandStand` | `hand_stand` |  |
| `FreeWalk` | `SportClient.FreeWalk` | `free_walk` |  |
| `FreeBound` | `SportClient.FreeBound` | `free_bound` |  |
| `FreeJump` | `SportClient.FreeJump` | `free_jump` |  |
| `FreeAvoid` | `SportClient.FreeAvoid` | `free_avoid` |  |
| `ClassicWalk` | `SportClient.ClassicWalk` | `classic_walk` |  |
| `WalkUpright` | `SportClient.WalkUpright` | `walk_upright` |  |
| `CrossStep` | `SportClient.CrossStep` | `cross_step` |  |
| `AutoRecoverSet` | — | `auto_recover_set` |  |
| `AutoRecoverGet` | — | `auto_recover_get` |  |
| `StaticWalk` | `SportClient.StaticWalk` | `static_walk` |  |
| `TrotRun` | `SportClient.TrotRun` | `trot_run` |  |
| `EconomicGait` | — | `economic_gait` |  |
| `SwitchAvoidMode` | `SportClient.SwitchAvoidMode` | `switch_avoid_mode` |  |

Python 独有：`AutoRecoveryGet`、`AutoRecoverySet`。

#### g1 Loco

- C++：`g1/loco/g1_loco_client.hpp` 中的 `LocoClient`
- Python：`g1/loco/g1_loco_client.py` 中的 `LocoClient`
- Rust：`unitree_sdk2::robot::g1::loco::LocoClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `GetFsmId` | `LocoClient.GetFsmId` | `get_fsm_id` |  |
| `GetFsmMode` | — | `get_fsm_mode` |  |
| `GetBalanceMode` | — | `get_balance_mode` |  |
| `GetSwingHeight` | — | `get_swing_height` |  |
| `GetStandHeight` | — | `get_stand_height` |  |
| `GetPhase` | — | `get_phase` |  |
| `SetFsmId` | `LocoClient.SetFsmId` | `set_fsm_id` |  |
| `SetBalanceMode` | `LocoClient.SetBalanceMode` | `set_balance_mode` |  |
| `SetSwingHeight` | — | `set_swing_height` |  |
| `SetStandHeight` | `LocoClient.SetStandHeight` | `set_stand_height` |  |
| `SetVelocity` | `LocoClient.SetVelocity` | `set_velocity` |  |
| `SetTaskId` | `LocoClient.SetTaskId` | `set_task_id` |  |
| `SwitchToUserCtrl` | `LocoClient.SwitchToUserCtrl` | `switch_to_user_ctrl` |  |
| `SwitchToInternalCtrl` | `LocoClient.SwitchToInternalCtrl` | `switch_to_internal_ctrl` |  |
| `Damp` | `LocoClient.Damp` | `damp` |  |
| `Start` | `LocoClient.Start` | `start` |  |
| `Squat` | — | `squat` |  |
| `Sit` | `LocoClient.Sit` | `sit` |  |
| `StandUp` | — | `stand_up` |  |
| `ZeroTorque` | `LocoClient.ZeroTorque` | `zero_torque` |  |
| `StopMove` | `LocoClient.StopMove` | `stop_move` |  |
| `HighStand` | `LocoClient.HighStand` | `high_stand` |  |
| `LowStand` | `LocoClient.LowStand` | `low_stand` |  |
| `Move` | `LocoClient.Move` | `r#move` / `move_with_mode` | 3 参重载 → `r#move`；4 参重载 → `move_with_mode(..., continuous)` |
| `BalanceStand` | `LocoClient.BalanceStand` | `balance_stand` |  |
| `ContinuousGait` | — | `continuous_gait` |  |
| `SwitchMoveMode` | — | `switch_move_mode` |  |
| `WaveHand` | `LocoClient.WaveHand` | `wave_hand` |  |
| `ShakeHand` | `LocoClient.ShakeHand` | `shake_hand` |  |
| `SetSpeedMode` | `LocoClient.SetSpeedMode` | `set_speed_mode` |  |
| `GetMimicMotion` | — | `get_mimic_motion` |  |

Python 独有：`Squat2StandUp`、`Lie2StandUp`、`StandUp2Squat`。

#### h1 Loco

- C++：`h1/loco/h1_loco_client.hpp` 中的 `LocoClient`
- Python：`h1/loco/h1_loco_client.py` 中的 `LocoClient`
- Rust：`unitree_sdk2::robot::h1::loco::LocoClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `GetFsmId` | — | `get_fsm_id` |  |
| `GetFsmMode` | — | `get_fsm_mode` |  |
| `GetBalanceMode` | — | `get_balance_mode` |  |
| `GetSwingHeight` | — | `get_swing_height` |  |
| `GetStandHeight` | — | `get_stand_height` |  |
| `GetPhase` | — | `get_phase` |  |
| `EnableOdom` | — | `enable_odom` |  |
| `DisableOdom` | — | `disable_odom` |  |
| `GetOdom` | — | `get_odom` |  |
| `SetFsmId` | `LocoClient.SetFsmId` | `set_fsm_id` |  |
| `SetBalanceMode` | — | `set_balance_mode` |  |
| `SetSwingHeight` | — | `set_swing_height` |  |
| `SetStandHeight` | `LocoClient.SetStandHeight` | `set_stand_height` |  |
| `SetVelocity` | `LocoClient.SetVelocity` | `set_velocity` |  |
| `SetPhase` | — | `set_phase` |  |
| `SetTargetPos` | — | `set_target_pos` |  |
| `SetTaskId` | — | `set_task_id` |  |
| `Damp` | `LocoClient.Damp` | `damp` |  |
| `Start` | `LocoClient.Start` | `start` |  |
| `StandUp` | `LocoClient.StandUp` | `stand_up` |  |
| `ZeroTorque` | `LocoClient.ZeroTorque` | `zero_torque` |  |
| `StopMove` | `LocoClient.StopMove` | `stop_move` |  |
| `HighStand` | `LocoClient.HighStand` | `high_stand` |  |
| `LowStand` | `LocoClient.LowStand` | `low_stand` |  |
| `Move` | `LocoClient.Move` | `r#move` / `move_with_mode` | 3 参重载 → `r#move`；4 参重载 → `move_with_mode(..., continuous)` |
| `BalanceStand` | — | `balance_stand` |  |
| `ContinuousGait` | — | `continuous_gait` |  |
| `SwitchMoveMode` | — | `switch_move_mode` |  |
| `SetNextFoot` | — | `set_next_foot` |  |
| `WaveHand` | — | `wave_hand` |  |
| `ShakeHand` | — | `shake_hand` |  |

#### h2 Loco

- C++：`h2/loco/h2_loco_client.hpp` 中的 `LocoClient`
- Python：`h2/loco/h2_loco_client.py` 中的 `LocoClient`
- Rust：`unitree_sdk2::robot::h2::loco::LocoClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `GetFsmId` | `LocoClient.GetFsmId` | `get_fsm_id` |  |
| `GetFsmMode` | `LocoClient.GetFsmMode` | `get_fsm_mode` |  |
| `GetBalanceMode` | `LocoClient.GetBalanceMode` | `get_balance_mode` |  |
| `GetSwingHeight` | `LocoClient.GetSwingHeight` | `get_swing_height` |  |
| `GetStandHeight` | `LocoClient.GetStandHeight` | `get_stand_height` |  |
| `GetPhase` | `LocoClient.GetPhase` | `get_phase` |  |
| `GetArmSdkStatus` | `LocoClient.GetArmSdkStatus` | `get_arm_sdk_status` |  |
| `GetAvailableFsmIds` | `LocoClient.GetAvailableFsmIds` | `get_available_fsm_ids` |  |
| `SetFsmId` | `LocoClient.SetFsmId` | `set_fsm_id` |  |
| `SetBalanceMode` | `LocoClient.SetBalanceMode` | `set_balance_mode` |  |
| `SetPunchApi` | `LocoClient.SetPunchApi` | `set_punch_api` |  |
| `SetSwingHeight` | `LocoClient.SetSwingHeight` | `set_swing_height` |  |
| `SetStandHeight` | `LocoClient.SetStandHeight` | `set_stand_height` |  |
| `SetVelocity` | `LocoClient.SetVelocity` | `set_velocity` |  |
| `SetTaskId` | `LocoClient.SetTaskId` | `set_task_id` |  |
| `SetArmSdkStatus` | `LocoClient.SetArmSdkStatus` | `set_arm_sdk_status` |  |
| `Damp` | `LocoClient.Damp` | `damp` |  |
| `Start` | `LocoClient.Start` | `start` |  |
| `Squat` | `LocoClient.Squat` | `squat` |  |
| `Sit` | `LocoClient.Sit` | `sit` |  |
| `StandUp` | `LocoClient.StandUp` | `stand_up` |  |
| `ZeroTorque` | `LocoClient.ZeroTorque` | `zero_torque` |  |
| `StopMove` | `LocoClient.StopMove` | `stop_move` |  |
| `HighStand` | `LocoClient.HighStand` | `high_stand` |  |
| `LowStand` | `LocoClient.LowStand` | `low_stand` |  |
| `Move` | `LocoClient.Move` | `r#move` / `move_with_mode` | 3 参重载 → `r#move`；4 参重载 → `move_with_mode(..., continuous)` |
| `BalanceStand` | `LocoClient.BalanceStand` | `balance_stand` |  |
| `ContinuousGait` | `LocoClient.ContinuousGait` | `continuous_gait` |  |
| `SwitchMoveMode` | `LocoClient.SwitchMoveMode` | `switch_move_mode` |  |
| `WaveHand` | `LocoClient.WaveHand` | `wave_hand` |  |
| `ShakeHand` | `LocoClient.ShakeHand` | `shake_hand` |  |
| `SetSpeedMode` | `LocoClient.SetSpeedMode` | `set_speed_mode` |  |
| `EnableArmSDK` | `LocoClient.EnableArmSDK` | `enable_arm_sdk` |  |
| `DisableArmSDK` | `LocoClient.DisableArmSDK` | `disable_arm_sdk` |  |

#### r1 Loco

- C++：`r1/loco/r1_loco_client.hpp` 中的 `LocoClient`
- Python：`r1/loco/r1_loco_client.py` 中的 `LocoClient`
- Rust：`unitree_sdk2::robot::r1::loco::LocoClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `GetFsmId` | — | `get_fsm_id` |  |
| `GetFsmMode` | — | `get_fsm_mode` |  |
| `SetFsmId` | `LocoClient.SetFsmId` | `set_fsm_id` |  |
| `SetVelocity` | `LocoClient.SetVelocity` | `set_velocity` |  |
| `Damp` | `LocoClient.Damp` | `damp` |  |
| `Start` | `LocoClient.Start` | `start` |  |
| `StandUp` | — | `stand_up` |  |
| `LieDown` | `LocoClient.StandUp2Lie` | `lie_down` | C++ 2026-11 新增；FSM 702，与 Python 同名异写 |
| `GetUp` | `LocoClient.Lie2StandUp` | `get_up` | C++ 组合语义：`StandUp` → 阻塞 3 秒 → FSM 701；Rust 以异步等待保留同一序列 |
| `ZeroTorque` | `LocoClient.ZeroTorque` | `zero_torque` |  |
| `StopMove` | `LocoClient.StopMove` | `stop_move` |  |
| `Move` | `LocoClient.Move` | `r#move` / `move_with_mode` | 3 参重载 → `r#move`；4 参重载 → `move_with_mode(..., continuous)` |
| `SwitchMoveMode` | — | `switch_move_mode` |  |
| `SetSpeedMode` | — | `set_speed_mode` |  |

Python 独有：`WaveHand`、`Stance`、`ShakeHand`、`SetTaskId`。

#### b2 RobotState

- C++：`b2/robot_state/robot_state_client.hpp` 中的 `RobotStateClient`
- Python：`b2/robot_state/robot_state_client.py` 中的 `RobotStateClient`
- Rust：`unitree_sdk2::robot::b2::robot_state::RobotStateClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `ServiceList` | `RobotStateClient.ServiceList` | `service_list` |  |
| `ServiceSwitch` | `RobotStateClient.ServiceSwitch` | `service_switch` |  |
| `SetReportFreq` | `RobotStateClient.SetReportFreq` | `set_report_freq` |  |
| `LowPowerSwitch` | `RobotStateClient.LowPowerSwitch` | `low_power_switch` |  |
| `LowPowerStatus` | `RobotStateClient.LowPowerStatus` | `low_power_status` |  |
| `GetPkgVersion` | `RobotStateClient.GetPkgVersion` | `get_pkg_version` |  |

#### go2 RobotState

- C++：`go2/robot_state/robot_state_client.hpp` 中的 `RobotStateClient`
- Python：`go2/robot_state/robot_state_client.py` 中的 `RobotStateClient`
- Rust：`unitree_sdk2::robot::go2::robot_state::RobotStateClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `ServiceList` | `RobotStateClient.ServiceList` | `service_list` |  |
| `ServiceSwitch` | `RobotStateClient.ServiceSwitch` | `service_switch` |  |
| `SetReportFreq` | `RobotStateClient.SetReportFreq` | `set_report_freq` |  |

#### go2 ObstaclesAvoid

- C++：`go2/obstacles_avoid/obstacles_avoid_client.hpp` 中的 `ObstaclesAvoidClient`
- Python：`go2/obstacles_avoid/obstacles_avoid_client.py` 中的 `ObstaclesAvoidClient`
- Rust：`unitree_sdk2::robot::go2::obstacles_avoid::ObstaclesAvoidClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `SwitchSet` | `ObstaclesAvoidClient.SwitchSet` | `switch_set` |  |
| `SwitchGet` | `ObstaclesAvoidClient.SwitchGet` | `switch_get` |  |
| `Move` | `ObstaclesAvoidClient.Move` | `r#move` | Rust 关键字冲突，使用原始标识符 |
| `UseRemoteCommandFromApi` | `ObstaclesAvoidClient.UseRemoteCommandFromApi` | `use_remote_command_from_api` |  |
| `MoveToAbsolutePosition` | `ObstaclesAvoidClient.MoveToAbsolutePosition` | `move_to_absolute_position` |  |
| `MoveToIncrementPosition` | `ObstaclesAvoidClient.MoveToIncrementPosition` | `move_to_increment_position` |  |

#### go2 Utrack

- C++：`go2/utrack/utrack_client.hpp` 中的 `UtrackClient`
- Python：上游无此客户端
- Rust：`unitree_sdk2::robot::go2::utrack::UtrackClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `SwitchSet` | — | `switch_set` |  |
| `SwitchGet` | — | `switch_get` |  |
| `IsTracking` | — | `is_tracking` |  |

#### a2 Audio

- C++：`a2/audio/audio_client.hpp` 中的 `AudioClient`
- Python：`a2/audio/audio_client.py` 中的 `AudioClient`
- Rust：`unitree_sdk2::robot::a2::audio::AudioClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `TtsMaker` | `AudioClient.TtsMaker` | `tts_maker` |  |
| `GetVolume` | `AudioClient.GetVolume` | `get_volume` |  |
| `SetVolume` | `AudioClient.SetVolume` | `set_volume` |  |
| `PlayStream` | `AudioClient.PlayStream` | `play_stream` |  |
| `PlayStop` | `AudioClient.PlayStop` | `play_stop` |  |
| `LedControl` | `AudioClient.LedControl` | `led_control` |  |

#### g1 Audio

- C++：`g1/audio/g1_audio_client.hpp` 中的 `AudioClient`
- Python：`g1/audio/g1_audio_client.py` 中的 `AudioClient`
- Rust：`unitree_sdk2::robot::g1::audio::AudioClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `TtsMaker` | `AudioClient.TtsMaker` | `tts_maker` |  |
| `GetVolume` | `AudioClient.GetVolume` | `get_volume` |  |
| `SetVolume` | `AudioClient.SetVolume` | `set_volume` |  |
| `PlayStream` | `AudioClient.PlayStream` | `play_stream` |  |
| `PlayStop` | `AudioClient.PlayStop` | `play_stop` |  |
| `LedControl` | `AudioClient.LedControl` | `led_control` |  |

#### r1 Audio

- C++：`r1/audio/audio_client.hpp` 中的 `AudioClient`
- Python：上游无此客户端
- Rust：`unitree_sdk2::robot::r1::audio::AudioClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `TtsMaker` | — | `tts_maker` |  |
| `GetVolume` | — | `get_volume` |  |
| `SetVolume` | — | `set_volume` |  |
| `PlayStream` | — | `play_stream` |  |
| `PlayStop` | — | `play_stop` |  |
| `LedControl` | — | `led_control` |  |

#### as2 Audio

- C++：`as2/audio/audio_client.hpp` 中的 `AudioClient`
- Python：`as2/audio/audio_client.py` 中的 `None`
- Rust：`unitree_sdk2::robot::as2::audio::AudioClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `TtsMaker` | — | `tts_maker` |  |
| `GetVolume` | — | `get_volume` |  |
| `SetVolume` | — | `set_volume` |  |
| `PlayStream` | — | `play_stream` |  |
| `PlayStop` | — | `play_stop` |  |
| `LedControl` | — | `led_control` |  |

#### b2 BackVideo

- C++：`b2/back_video/back_video_client.hpp` 中的 `BackVideoClient`
- Python：`b2/back_video/back_video_client.py` 中的 `BackVideoClient`
- Rust：`unitree_sdk2::robot::b2::back_video::BackVideoClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `GetImageSample` | `BackVideoClient.GetImageSample` | `get_image_sample` |  |

#### b2 FrontVideo

- C++：`b2/front_video/front_video_client.hpp` 中的 `FrontVideoClient`
- Python：`b2/front_video/front_video_client.py` 中的 `FrontVideoClient`
- Rust：`unitree_sdk2::robot::b2::front_video::FrontVideoClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `GetImageSample` | `FrontVideoClient.GetImageSample` | `get_image_sample` |  |

#### go2 Video

- C++：`go2/video/video_client.hpp` 中的 `VideoClient`
- Python：`go2/video/video_client.py` 中的 `VideoClient`
- Rust：`unitree_sdk2::robot::go2::video::VideoClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `GetImageSample` | `VideoClient.GetImageSample` | `get_image_sample` |  |

#### MotionSwitcher

- C++：`b2/motion_switcher/motion_switcher_client.hpp` 中的 `MotionSwitcherClient`
- Python：`comm/motion_switcher/motion_switcher_client.py` 中的 `MotionSwitcherClient`
- Rust：`unitree_sdk2::robot::<型号>::motion_switcher::MotionSwitcherClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `CheckMode` | `MotionSwitcherClient.CheckMode` | `check_mode` |  |
| `SelectMode` | `MotionSwitcherClient.SelectMode` | `select_mode` |  |
| `ReleaseMode` | `MotionSwitcherClient.ReleaseMode` | `release_mode` |  |
| `SetSilent` | — | `set_silent` |  |
| `GetSilent` | — | `get_silent` |  |

#### b2 Config

- C++：`b2/config/config_client.hpp` 中的 `ConfigClient`
- Python：上游无此客户端
- Rust：`unitree_sdk2::robot::b2::config::ConfigClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `Set` | — | `set` |  |
| `Get` | — | `get` |  |
| `Del` | — | `delete` |  |
| `Meta` | — | `meta` / `meta_json` | `meta` 返回 `ConfigMeta`；`meta_json` 返回原始 JSON 文本 |
| `SubscribeChangeStatus` | — | `subscribe_change_status` |  |
| `ChangeStatusMessageHandler` | — | `ConfigSubscription::recv` | C++ 回调改为异步订阅流 |

#### go2 Config

- C++：`go2/config/config_client.hpp` 中的 `ConfigClient`
- Python：上游无此客户端
- Rust：`unitree_sdk2::robot::go2::config::ConfigClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `Set` | — | `set` |  |
| `Get` | — | `get` |  |
| `Del` | — | `delete` |  |
| `Meta` | — | `meta` / `meta_json` | `meta` 返回 `ConfigMeta`；`meta_json` 返回原始 JSON 文本 |
| `SubscribeChangeStatus` | — | `subscribe_change_status` |  |
| `ChangeStatusMessageHandler` | — | `ConfigSubscription::recv` | C++ 回调改为异步订阅流 |

#### g1 Agv

- C++：`g1/agv/g1_agv_client.hpp` 中的 `AgvClient`
- Python：上游无此客户端
- Rust：`unitree_sdk2::robot::g1::agv::AgvClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `Move` | — | `r#move` | Rust 关键字冲突，使用原始标识符 |
| `HeightAdjust` | — | `height_adjust` |  |

#### g1 Arm

- C++：`g1/arm/g1_arm_action_client.hpp` 中的 `G1ArmActionClient`
- Python：`g1/arm/g1_arm_action_client.py` 中的 `G1ArmActionClient`
- Rust：`unitree_sdk2::robot::g1::arm::ArmActionClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `ExecuteAction` | `G1ArmActionClient.ExecuteAction` | `execute_action` / `execute_custom_action` | action_id → `execute_action`；action_name → `execute_custom_action` |
| `StopCustomAction` | — | `stop_custom_action` |  |
| `GetActionList` | `G1ArmActionClient.GetActionList` | `get_action_list` |  |

#### h2 Arm

- C++：`h2/arm/h2_arm_action_client.hpp` 中的 `H2ArmActionClient`
- Python：上游无此客户端
- Rust：`unitree_sdk2::robot::h2::arm::ArmActionClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `ExecuteAction` | — | `execute_action` / `execute_custom_action` | action_id → `execute_action`；action_name → `execute_custom_action` |
| `StopCustomAction` | — | `stop_custom_action` |  |
| `GetActionList` | — | `get_action_list` |  |

#### b2/go2 Vui

- C++：`go2/vui/vui_client.hpp` 中的 `VuiClient`
- Python：`go2/vui/vui_client.py` 中的 `VuiClient`
- Rust：`unitree_sdk2::robot::{b2,go2}::vui::VuiClient`

| C++ 方法 | Python 方法 | Rust 方法 | 备注 |
| --- | --- | --- | --- |
| `SetSwitch` | `VuiClient.SetSwitch` | `set_switch` |  |
| `GetSwitch` | `VuiClient.GetSwitch` | `get_switch` |  |
| `SetVolume` | `VuiClient.SetVolume` | `set_volume` |  |
| `GetVolume` | `VuiClient.GetVolume` | `get_volume` |  |
| `SetBrightness` | `VuiClient.SetBrightness` | `set_brightness` |  |
| `GetBrightness` | `VuiClient.GetBrightness` | `get_brightness` |  |

## 四、差异与取舍

### 1. C++ 有、Python 无（Rust 跟随 C++ 补齐）

| 客户端 | Python 缺失的方法 |
| --- | --- |
| A2 Sport | `ResetEstimator`、`Trajectory` |
| AS2 Sport | `Greeting`、`Heart`、`Content`、`Dance1`、`Dance2`、`Handshake`、`Stretch`、`Sit`、`FrontJump`、`PushUp`、`UpJump` |
| B2 Sport | `Euler`、`FreeHeight`、`GaitHeight` |
| Go2 Sport | `AutoRecoverSet`、`AutoRecoverGet`、`EconomicGait` |
| G1 Loco | `GetFsmMode`、`GetBalanceMode`、`GetSwingHeight`、`GetStandHeight`、`GetPhase`、`SetSwingHeight`、`Squat`、`StandUp`、`ContinuousGait`、`SwitchMoveMode`、`GetMimicMotion` |
| H1 Loco | 20 个方法，含里程计 `EnableOdom`/`DisableOdom`/`GetOdom`、`SetPhase`、`SetTargetPos`、`SetNextFoot`、`WaveHand`、`ShakeHand` 等 |
| R1 Loco | `GetFsmId`、`GetFsmMode`、`SetSpeedMode`、`StandUp`、`SwitchMoveMode` |
| MotionSwitcher | `SetSilent`、`GetSilent` |
| G1 Arm | `StopCustomAction` |

Rust 以 C++ 头文件为准，上述方法均已实现；只有 Python 客户端存在时，才把它作为补充证据。

### 2. Python 有、C++ 头文件无

| 客户端 | Python 独有 | Rust 处理 |
| --- | --- | --- |
| G1 Loco | `Squat2StandUp`、`Lie2StandUp`、`StandUp2Squat` | 视为 Python 组合封装，不实现；Rust 暴露对应的 `squat`/`stand_up`/`sit` 原子操作 |
| R1 Loco | `Stance`、`WaveHand`、`ShakeHand`、`SetTaskId` | C++ 头文件无声明，Rust 不凭 Python 猜测协议；`Lie2StandUp`/`StandUp2Lie` 已由 C++ `GetUp`/`LieDown` 覆盖 |
| Go2 Sport | `AutoRecoverySet`、`AutoRecoveryGet` | 与 C++ `AutoRecoverSet`/`AutoRecoverGet` 同名异写；Rust 保留 C++ 名称 `auto_recover_set` / `auto_recover_get` |
| B2 Sport | `FreeEuler` | C++ 无此名；Rust 提供 `free_euler`，保留与 Python 相同的能力但以 C++ 语义为准 |

### 3. 有意不做的接口

- RPC 服务端与机器人端业务实现。
- 实体游戏手柄输入；只提供 40 字节帧解析与滤波。
- Python 的私有辅助方法（`_CallBase` 等）；Rust 只公开语义明确的 `call`/`notify`/`call_binary`。
- Python 的 FSM 组合封装；这类组合语义需要型号状态机知识，不能仅凭 Python 源码推断。

### 4. 覆盖结论

- 除 C++ 内部辅助 `_fsm_api` 外，所有 C++ 客户端公开业务方法在 Rust 中都有对应入口，没有“静默缺失”。
- 同名重载被拆成语义明确的 Rust 方法：`Move` → `r#move`/`move_with_mode`，`ExecuteAction` → `execute_action`/`execute_custom_action`，`Meta` → `meta`/`meta_json`。
- 回调式 API 统一改为异步接口：`SetDataHandler` → 订阅流/回调订阅，`ChangeStatusMessageHandler` → `ConfigSubscription::recv`。
- 共享服务按型号暴露：`AudioClient`、`ConfigClient`、`MotionSwitcherClient` 的实现只在 `robot::service`，对外路径为 `robot::<型号>::<service>`。
- H2X 上游未声明客户端头文件，只提供 `unitree_hg` 低层示例与 `h2x/common/terminations.hpp`（与 H2 版本逐函数等价）；`robot::h2x` 是 `h2` 的别名，方法集与 H2 一致。
