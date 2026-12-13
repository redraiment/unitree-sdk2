# 协议接口

本文说明 `unitree-sdk2` 与上游 SDK2 之间的线格式与调用约定。分层结构见 [`architecture.md`](architecture.md)，逐方法对照见 [`method-mapping.md`](method-mapping.md)。

## 一、主题与命名

### 1. 高层服务（RPC）

每项服务使用一对主题：

```
rt/api/<service>/request
rt/api/<service>/response
```

请求与响应类型固定为 `unitree_api::msg::dds_::Request_` / `Response_`。服务名、API 版本与 API ID 必须与 C++ 头文件一致：

| 客户端 | 服务名 | API 版本 | 备注 |
| --- | --- | --- | --- |
| A2 / AS2 / B2 / Go2 Sport | `sport` | `1.0.0.1` | 各型号 API ID 子集不同 |
| G1 / H2 / R1 Loco | `sport` | `1.0.0.0` | 与 Sport 共用主题，API ID 不同 |
| H1 Loco | `loco` | `2.0.0.0` | 独立服务名 |
| G1 / H2 Arm | `arm` | `1.0.0.14` | |
| G1 AGV | `agv` | `1.0.0.1` | |
| Audio（A2/AS2/G1/R1） | `voice` | `1.0.0.0` | 含 TTS、音量、灯效、流播放 |
| Config（B2/Go2） | `config` | `1.0.0.1` | |
| MotionSwitcher | `motion_switcher` | `1.0.0.1` | 6 个型号共用实现 |
| B2 / Go2 RobotState | `robot_state` | `1.0.0.2` / `1.0.0.1` | B2 多低功耗与版本查询 |
| Go2 ObstaclesAvoid | `obstacles_avoid` | `1.0.0.2` | |
| Go2 Utrack | `uwbswitch` | `1.0.0.1` | |
| Go2 Video | `videohub` | `1.0.0.0` | |
| B2 前/后视频 | `front_videohub` / `back_videohub` | `1.0.0.0` | |
| Go2 / B2 VUI | `vui` | `1.0.0.0` | |

### 2. 低层数据主题

直接使用上游主题名，不做别名：

| 主题 | 方向 | 类型 |
| --- | --- | --- |
| `rt/lowstate` | 订阅 | `unitree_go` 或 `unitree_hg` 的 `LowState_` |
| `rt/lowcmd` | 发布 | 对应 `LowCmd_` |
| `rt/wirelesscontroller` | 订阅 | `WirelessController_` |
| `rt/sportmodestate` | 订阅 | `SportModeState_` |
| `rt/motorcmds` / `rt/motorstates` | 订阅/发布 | 电机命令与状态 |
| `rt/config_change_status` | 订阅 | `ConfigChangeStatus_` |
| `rt/arm_sdk`、手部状态主题 | 订阅/发布 | 对应 IDL 类型 |

## 二、IDL 绑定与生成

`src/protocol/idl/generated/` 下的代码由 `tools/generate_idl.py` 生成，输入是 `providers/unitree_sdk2` 子模块中的 C++ 头文件：

- `include/unitree/idl/**/*.hpp`：消息结构；
- `include/unitree/robot/internal/internal_idl_decl/*.hpp`：RPC 请求/响应等内部类型。

生成器按类型名前缀归档模块：

| DDS 模块 | Rust 模块 | 测试 domain |
| --- | --- | --- |
| `unitree_api` | `api` | 221 |
| `unitree_go` | `go2` | 222 |
| `unitree_hg` | `hg` | 223 |
| `unitree_hg_doubleimu` | `hg_doubleimu` | 224 |
| ROS 2 兼容类型（`ros2_`） | `ros2` | 225 |

每个类型输出：

- Rust 结构体、`DdsType` 实现与 XTypes 元数据常量；
- `metadata/<module>/<Type>.info.bin`、`<Type>.map.bin`：从上游头文件提取的 TypeInformation / TypeMapping 字节，经 `include_bytes!` 编入；
- `fixtures/<module>/<Type>.cdr`：生成器独立构造的 XCDR1 样本，用于逐字节比对；
- 可选的 `<Type>.memory`：调用 C++ 编译器生成的内存布局样本，仅用于 CRC 类型。

生成规则：

1. Rust 类型名保留 DDS 类型名，仅去掉末尾下划线；少数上游命名做固定重命名（`IMUState_` → `ImuState`、`Pose2D_` → `Pose2d`、`String_` → `StringMsg`）。
2. 字段顺序、数组长度、整数宽度、默认全零值严格跟随 C++ 声明。
3. Rust 关键字字段使用原始标识符（如 `r#type`），不改变线格式。
4. 生成器不写 `generated/mod.rs`；模块声明与 feature 门控由手写文件维护。
5. `cargo xtask generate-idl` 是唯一入口；生成后 `git status --porcelain` 必须为空，CI 的 `generated` 作业会重跑并校验。

## 三、CDR / XCDR1 编码

- 使用 XCDR1 小端序；结构体成员按声明顺序排列，遵循 XTypes 对齐规则。
- `bool` 占 1 字节；整数与浮点按声明宽度编码，不做隐式提升。
- 固定长度数组编码为连续元素；`Vec<T>` 对应 IDL sequence，先长度后元素。
- 字符串使用 DDS 原生转换：写入拒绝内嵌 NUL；读取对非 UTF-8 采用有损解码。
- 任意二进制载荷放 `Vec<u8>` 字段，不放 `String`。
- 时间、状态等嵌套结构按值内联，不引入额外指针或包装层。

验证手段：

- `.cdr` 样本逐字节比对，任何字段顺序/对齐错误都会立刻暴露；
- `.info.bin` / `.map.bin` 保证 XTypes 元数据与上游一致，否则跨实现发现（discovery）可能失败；
- `src/testing/interop.rs` 通过外部进程与另一版 SDK 对拷消息，覆盖真实 DDS 路径。

## 四、包 CRC（C++ 内存布局）

低层 `LowCmd` / `LowState` 等类型带有 `crc` 字段，计算方式不是简单的字段拼接，而是按 C++ 结构体在内存中的实际布局（含对齐填充字节）计算：

- `crc.rs` 提供 `update_crc` / `verify_crc` 及按类型选择的 CRC 算法；
- 生成器可调用 C++ 编译器产出 `.memory` 样本，验证 Rust 计算的输入字节与 C++ 完全一致；
- 修改任何低层消息字段都必须重跑 `cargo xtask generate-idl --cpp-crc` 并更新样本。

应用层只应通过 `verify_crc()` 判断状态帧是否可信，不要自行重算字段。

## 五、RPC 协议

### 1. 消息结构

`Request`：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `header.identity.id` | `i64` | 请求唯一 ID，用于匹配响应 |
| `header.identity.api_id` | `i64` | 服务内 API ID |
| `header.lease.id` | `i64` | 租约 ID；0 表示无租约 |
| `header.policy.priority` | `i32` | 调用优先级，由注册表决定 |
| `header.policy.noreply` | `bool` | 是否只发不等待回复 |
| `parameter` | `String` | JSON 文本参数 |
| `binary` | `Vec<u8>` | 二进制载荷（图像、PCM 等） |

`Response` 对应包含 `header`（`identity` + `status.code`）、`data` 与 `binary`。

### 2. 调用流程

1. 客户端连接时创建 `rt/api/<service>/request` 发布者与 `/response` 订阅者。
2. 构造请求：`id` 由纳秒时钟 + 原子自增生成，保证并发唯一；`api_id` 必须已在客户端注册表登记。
3. 将 `id` 放入待处理表，发布请求，等待 `oneshot` 回复。
4. 回复到达后按 `identity.id` 唤醒；未知、重复、已取消或迟到的回复被丢弃。
5. 校验回复的 `api_id` 与请求一致，再按 `status` 决定成功或 `Error::Remote(code)`。
6. 发送失败、超时、取消或客户端关闭都会移除待处理项，避免泄漏。

### 3. API ID 与优先级

- `api_id <= 100` 视为内部 API：优先级 0、租约 0，不要求注册。
- 业务 API 必须通过 `RpcClient::connect(..., api_ids)` 注册，注册值为优先级；未注册调用返回 `Error::ApiNotRegistered`。
- 常用内部 ID：`1` 查询服务版本、`2` Noop、`101` 申请租约、`102` 续租。

### 4. 超时与重试

- 默认超时 1 秒；`set_timeout` 接受任意 `Duration`，内部截断为整数微秒。
- 零超时表示无限期等待回复、取消或关闭。
- 发布完成后才开始计算回复超时，与 C++ 的 `RequestFuture` 语义一致。
- 仅 `server_api_version` 按 C++ 行为重试一次，固定 1 秒超时；其他调用不自动重试。

### 5. 状态码与错误

- 非零 `status` 默认转为 `Error::Remote(code)`；需要先解析载荷再判状态的 C++ 方法使用 `request_raw`。
- 客户端本地错误码通过 `Error::code()` 映射：`3102` 发送失败、`3103` 未注册、`3104` 超时、`3105` API 不匹配、`3106` 载荷非法，其他本地错误为 `3001`。
- 各服务的业务错误码（如 `UT_SWITCH_ERR_*`、`UT_CONFIG_ERR_*`）以 `pub const` 形式保留在对应模块，数值与 C++ 一致。

## 六、租约（Lease）

- `LeaseContext { id, term }`：`term` 为微秒；`id == 0` 表示无效。
- `LeaseClient::connect` 使用上游约定的持有者上下文（`hostname/service/pid`）申请租约。
- 续租间隔为租期的 30%，截断到微秒；服务端报告租约不存在时重新申请。
- 释放最后一个租约句柄或调用 `close` 停止续租；关联到 `RpcClient` 后，业务请求自动携带 `lease.id`。
- 内部 API 与 Noop 始终使用租约 0。

## 七、40 字节无线遥控帧

`protocol::remote` 按小端序解析固定 40 字节：

| 偏移 | 长度 | 字段 |
| --- | --- | --- |
| 0 | 2 | `header` |
| 2 | 2 | `buttons`（`u16` 位图） |
| 4 | 4 | `lx`（f32） |
| 8 | 4 | `rx`（f32） |
| 12 | 4 | `ry`（f32） |
| 16 | 4 | `l2`（f32） |
| 20 | 4 | `ly`（f32） |
| 24 | 16 | `reserved` |

按键行为遵循 `common/unitree_joystick.hpp`：点击间隔严格小于 500 ms 计为连击；摇杆轴使用正阈值；扳机输入做平滑。`RemoteTracker` 组合按键与摇杆，生成可直接写入 `LowState.wireless_remote` 的 40 字节帧。

## 八、QoS、Domain 与网卡

- 默认 domain 为调用方传入的 `domain_id`；`ChannelFactory::new(0)` 使用 domain 0。
- `ChannelQos` 支持 participant、publisher、subscriber、topic、writer、reader 六级覆盖；未覆盖项使用 CycloneDDS 默认值。
- `Qos` / `QosBuilder` 暴露可靠性、持久性、历史、deadline、lifespan、ownership 等策略。
- `ChannelFactory::with_interface(domain, iface)` 生成只绑定指定网卡的 DDS XML 并写入 `CYCLONEDDS_URI`；必须在创建任何线程之前调用。
- 测试与 CI 使用 `tests/fixtures/cyclonedds-loopback.xml`，避免绑定真实机器人网卡。

## 九、兼容性原则

1. 主题名、DDS 类型名、XTypes 元数据、字段顺序与数值错误码是硬契约，不得重命名或重排。
2. 上游疑似缺陷默认保持兼容；确需修正时单独记录并评估对 C++/Python 互操作的影响。
3. C++ 与 Python 冲突时以 C++ 为准；Python 独有接口只在证据充分时补充。
4. 任何生成物变化都必须能由 `cargo xtask generate-idl` 复现，并保持生成器幂等。
5. 协议变更需同时更新本文件、`architecture.md` 的相关约束与 `method-mapping.md` 的接口对照。
