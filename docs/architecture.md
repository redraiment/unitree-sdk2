# 架构设计

本文描述 `unitree-sdk2` 的分层、依赖方向、并发模型与扩展约束。目录级盘点见 [`目录结构.md`](目录结构.md)，线格式与 RPC 细节见 [`protocol.md`](protocol.md)，逐方法对照见 [`method-mapping.md`](method-mapping.md)。

## 一、定位与边界

`unitree-sdk2` 是一个纯 Rust 的宇树 SDK2 客户端库：

- 只实现**客户端**：订阅机器人状态、发布低层指令、调用 `rt/api/<service>` 上的 RPC 服务。
- 不包含 RPC 服务端、不模拟机器人、不接管实体游戏手柄。
- 底层通过 `cyclonedds-rust-sys` 直接调用 Eclipse CycloneDDS 的 C API，不链接宇树预编译的 C++/Python 库。
- 上游 `unitree_sdk2`（C++）是协议权威，`unitree_sdk2_python` 只作补充；两者冲突时以 C++ 为准。

因此，库的职责边界是“协议正确 + 异步安全 + 型号 API 清晰”，而不是复刻上游的进程模型或日志/配置框架。

## 二、四层结构

```
┌──────────────────────────────────────────────┐
│ robot      型号领域层：Sport/Loco/Arm/...     │
├──────────────────────────────────────────────┤
│ protocol   线格式与 RPC：IDL、RPC、遥控帧      │
├──────────────────────────────────────────────┤
│ transport  DDS 发布/订阅、QoS、到达跟踪        │
├──────────────────────────────────────────────┤
│ runtime    与业务无关的调度、队列、CRC、编解码  │
└──────────────────────────────────────────────┘
        error.rs 贯穿所有层，统一错误与状态码
```

依赖只能自上而下：`robot → protocol → transport → runtime`。反向依赖、跨层直达原生 DDS、或在 `runtime` 里引入机器人概念，都属于架构破坏。

### 1. `runtime/`：业务无关基础设施

| 文件 | 职责 |
| --- | --- |
| `schedule.rs` | 周期任务、频率采样，供控制循环与状态刷新复用 |
| `collections.rs` | 异步有界队列，带最旧消息淘汰 |
| `digest.rs` | CRC-32 与 CRC-16/MODBUS 查表实现 |
| `codec.rs` | XML 属性转义、兼容 C++ 的 JSON 数值/布尔反序列化 |

约束：不依赖 `transport`、`protocol`、`robot`；只放可独立测试的通用能力，不放某个型号的常量或业务判断。

### 2. `transport/`：DDS 通道抽象

对外类型：

- `ChannelFactory`：持有 domain participant，创建发布者/订阅者；支持 `new(domain)`、`with_qos(domain, ChannelQos)`、`with_interface(domain, iface)`。
- `ChannelPublisher<T>` / `ChannelSubscriber<T>`：类型化主题通道，`T: DdsType`。
- `Subscription`：回调式订阅句柄，提供最后到达时间、丢弃计数与关闭。
- `Qos` / `QosBuilder` / `ChannelQos`：participant、publisher、subscriber、topic、writer、reader 六级覆盖。

约束：

- 原生实体创建、读写、销毁都经 `tokio::task::spawn_blocking`，不得在异步工作线程上直接阻塞。
- `cyclonedds/` 是 `pub(crate)` 驱动细节，外部只能看到抽象通道与 QoS 契约；替换底层驱动不应影响上层 API。
- 原生接收回调只做“记录到达 + 唤醒”，用户回调永远在 Tokio 任务中执行。

### 3. `protocol/`：线格式与调用协议

| 子模块 | 职责 |
| --- | --- |
| `idl/` | DDS 消息结构、XTypes 元数据、XCDR1 样本、C++ 布局 CRC；`generated/` 为生成区，其余手写 |
| `rpc/` | `RpcClient`（请求/响应、超时、取消、API 注册）与 `LeaseClient`（租约申请/续期） |
| `remote.rs` | 40 字节无线遥控帧编解码、按键边沿检测、摇杆平滑 |

约束：

- DDS 类型名、主题名、字段顺序与上游保持一致；不得为了 Rust 命名习惯改线格式。
- `protocol` 不感知具体型号，型号差异通过 feature 与模块门控在 `idl` 和 `robot` 表达。
- RPC 层的数字 API ID、状态码与超时单位（微秒）是兼容性契约，不能随意重编号。

### 4. `robot/`：型号领域层

| 组成 | 职责 |
| --- | --- |
| `mod.rs` | `CallResponse`、`ClientTransport` trait，以及 `RpcClient` 对 trait 的实现 |
| `service/` | 跨型号共享实现：`audio`、`config`、`motion_switcher`，仅 `pub(crate)` |
| `<型号>/` | 该型号的 `sport`/`loco`/`arm`/`low_level` 等模块，以及共享服务的 2 行薄壳重导出 |
| `low_level/` | 低层实时控制模板：`MessagePublisher`、`StateSubscription`、`RemoteTracker`、终止条件 |

约束：

- 对外只有 `robot::<型号>::<服务>` 一个入口。`robot::service` 不公开，避免同一客户端出现两条加载路径。
- 型号薄壳不是冗余：它让 `use unitree_sdk2::robot::g1::motion_switcher::MotionSwitcherClient` 成立，同时避免 G1 用户被迫启用 `b2` feature。
- `low_level` 模板只放跨型号机制；关节索引、默认站姿等型号常量留在各自型号模块。

## 三、依赖与可见性规则

1. **单向依赖**：`robot` 可以引用 `protocol` / `transport`，`protocol` 可以引用 `transport`，`transport` 只能引用 `runtime`。
2. **错误统一**：所有层返回 `crate::Result<T>`；底层传输错误包成 `Error::Transport`，远程状态码保留为 `Error::Remote(i32)`。
3. **生成/手写隔离**：`src/protocol/idl/generated/` 只允许 `tools/generate_idl.py` 写入；手写逻辑放 `mod.rs`、`crc.rs`、`constructors.rs`。
4. **测试隔离**：`src/testing/` 只在 `#[cfg(test)]` 下编译，产品路径不得引用。
5. **服务可见性**：`robot::service` 为 `pub(crate)`，型号模块通过 `pub use` 暴露具体类型。

## 四、Feature 模型

默认不启用任何设备，公共传输、协议和运行时能力始终可用。

| feature | 含义 |
| --- | --- |
| `go2` / `b2` / `g1` / `h1` / `h2` / `r1` / `a2` / `as2` | 对应型号模块与 IDL 模块 |
| `go2w` / `b2w` / `g1d` / `h2x` | 衍生型号别名，复用基础型号客户端（`go2w = ["go2"]` 等） |
| `all-robots` | 聚合全部型号，用于文档、CI 全量编译 |

feature 同时门控：

- `robot::<型号>` 模块是否存在；
- `protocol::idl` 中 `go2` / `hg` / `hg_doubleimu` 等消息模块是否编译；
- 型号薄壳（如 `motion_switcher`）是否导出。

因此新增型号时，必须同时更新 `Cargo.toml`、`lib.rs` 之外的 `robot/mod.rs`、`protocol/idl/generated/mod.rs` 与生成器模块映射。

## 五、并发与生命周期

### 1. 运行时归属

所有异步 API 都要求调用方已进入 Tokio 运行时。库内部不创建全局运行时，也不假设单线程或多线程调度器。

### 2. 阻塞边界

CycloneDDS 的实体创建、历史缓存读取、写入与销毁可能阻塞，统一放入 `spawn_blocking`。原生实体的析构通过 `DeferredDrop` 绑定创建时捕获的运行时句柄，避免在异步工作线程上等待网络线程退出。

### 3. 关闭顺序

- `ChannelFactory::close(self)` 关闭共享 participant；已克隆的通道句柄仍可能短暂持有资源。
- `Subscription::close`、`ChannelSubscriber::close`、`StateSubscription::close` 等待接收任务退出。
- `RpcClient::close` 使所有待处理请求失败并中止回复分发任务；租约独立持有，需单独关闭。
- 应在关闭 Tokio 运行时之前关闭这些句柄；析构任务需要运行时仍然存活。

### 4. 环境变量约束

`ChannelFactory::with_interface` 会写入 `CYCLONEDDS_URI`。`std::env::set_var` 要求进程中没有其他线程访问环境变量，因此：

- 必须在创建 Tokio、DDS 或其他线程之前调用；
- 它是返回 future 的普通函数，不能在 `#[tokio::main]` 内调用；
- 该调用替换整个 DDS 配置，不会恢复旧值。

## 六、两条典型数据流

### 1. 高层 RPC 调用

```
LocoClient::get_fsm_id()
  → RpcClient::call(api_id, parameter)
    → 查 API 注册表得到 priority、lease_id
    → 构造 Request { identity.id, api_id, lease, policy, parameter, binary }
    → ChannelPublisher<Request>.write_with_wait("rt/api/sport/request")
    → ChannelSubscriber<Response> 收到回复
    → ResponseDispatcher 按 identity.id 唤醒 oneshot
    → 校验 api_id，检查 status，返回文本/二进制载荷
```

### 2. 低层状态订阅

```
ChannelFactory::subscriber::<LowState>("rt/lowstate")
  → 原生 DataReader + Listener
  → 到达事件写入 watch/队列，唤醒 Tokio 任务
  → StateSubscription::changed() 返回最新快照
  → 调用方校验 CRC、读取关节/IMU 字段
```

## 七、错误模型

`Error` 同时承载本地错误与远程状态：

| 变体 | 含义 | `code()` |
| --- | --- | --- |
| `Remote(i32)` | 服务端返回的 SDK 状态码 | 原样返回 |
| `Client(i32)` | 客户端本地 SDK 状态码 | 原样返回 |
| `ApiNotRegistered` | 调用了未注册的 API ID | 3103 |
| `Timeout` | 等待回复超时 | 3104 |
| `ApiMismatch` | 回复的 API ID 与请求不符 | 3105 |
| `InvalidResponse` / `Json` | 载荷解析失败 | 3106 |
| `Send` | 发布请求失败 | 3102 |
| 其他 | 参数、关闭、任务错误 | 3001 |

需要与 C++ 对齐数值错误码时调用 `Error::code()`，不要匹配字符串。

## 八、生成、手写与测试的边界

| 区域 | 规则 |
| --- | --- |
| `src/protocol/idl/generated/` | 生成器独占；禁止手改；`.gitattributes` 标记 `linguist-generated` |
| `src/protocol/idl/*.rs` | 手写扩展（CRC、构造器、模块声明） |
| `src/testing/` | 仅测试；跨进程互通、MockTransport、回环工厂、线格式断言 |
| `src/bin/` | 可运行示例；通过 `required-features` 门控型号相关程序 |

## 九、扩展检查清单

新增一个型号或客户端时，按顺序确认：

1. `Cargo.toml` 增加 feature，别名是否复用基础型号。
2. `src/robot/<型号>/mod.rs` 声明模块；共享服务加 2 行薄壳。
3. 协议常量（服务名、API 版本、API ID、错误码）逐项对照 C++ 头文件。
4. 请求/响应 JSON 字段名、数值类型、布尔编码与 C++ 一致；必要时用 `runtime::codec` 兼容 C++ 的 `0/1` 或字符串数字。
5. 若引入新 DDS 消息，更新 `tools/generate_idl.py` 的模块映射并重跑生成器。
6. 增加 `#[cfg(test)]` 单测；涉及原生 DDS 的测试使用回环夹具。
7. 运行 `cargo xtask check`，并确认 `cargo xtask generate-idl` 后工作区无差异。

## 十、明确不做的事

- 不提供 RPC 服务端、不模拟机器人状态机。
- 不封装实体遥控器输入设备，只提供 40 字节帧解码。
- 不引入同步阻塞 API；不提供全局单例或隐藏运行时。
- 不为了让 API “更 Rust” 而改变上游主题名、类型名、字段顺序或错误码。
