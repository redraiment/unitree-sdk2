# AGENTS.md

## 项目背景与参考基准

- `~/workspaces/embodied/unitree/unitree-sdk2`：当前项目主目录。
- `~/workspaces/embodied/unitree/unitree_sdk2`：宇树科技官方 C++ 版 SDK（权威参考）。
- `~/workspaces/embodied/unitree/unitree_sdk2_python`：宇树科技官方 Python 版 SDK（辅助参考）。

与官方封装 C++ 库的 [unitree_sdk2_rs](https://github.com/unitreerobotics/unitree_sdk2_rs) 不同，本项目参考 C++ 版 `unitree_sdk2` 与 Python 版 `unitree_sdk2_python`，从零开始用纯 Rust 实现 SDK 协议与机器人业务逻辑。底层 DDS 传输通过 `cyclonedds-rust-sys` 直接调用原生 Eclipse CycloneDDS C 库，不链接任何宇树预编译 C++ 库，不包含 RPC 服务端与实体游戏手柄输入。

**协议冲突裁决原则**：
- 当 Python 版本与 C++ 版本的实现逻辑存在冲突时，除非另有特别声明，**优先以 C++ 版本的逻辑为准**。
- 对于仅有声明、无内联实现的 C++ 客户端，以头文件和官方静态库反汇编结果为准，Python 实现作为补充参考（如 Python 独有接口或辅助方法）。
- 保留上游主题名、DDS 类型名、XTypes 元数据、数值错误码与 C++ 响应解析语义；对疑似上游缺陷保持兼容，未经明确确认不得擅自变更协议行为。

## 代码结构与核心约束

- **Cargo Feature 隔离**：默认不启用任何设备 feature，按型号按需启用（`go2`、`go2w`、`b2`、`b2w`、`g1`、`g1d`、`h1`、`h2`、`r1`、`a2`、`as2`、`all-robots`）。轮式/衍生型号复用对应上游设备的客户端模块。
- **模块划分（四层协议栈 + 统一错误）**：
  - `src/error.rs`：统一错误类型 `Error` / `Result`（隔离底层传输错误为 `TransportError`）。
  - `src/runtime/`：与业务逻辑无关的异步运行时基础设施，按功能拆分文件（`schedule.rs` 周期任务与频率采样、`collections.rs` 异步有界队列、`digest.rs` 通用 CRC 算法、`codec.rs` 内部编解码辅助）。
  - `src/transport/`：异步 Pub/Sub 通道（`ChannelFactory`、发布/订阅、到达时间跟踪）与 QoS 策略契约；原生 CycloneDDS FFI 驱动封装在 `pub(crate) mod cyclonedds/` 内，不对外泄露驱动实现细节。
  - `src/protocol/`：宇树通信协议与线格式层：
    - `protocol/idl/`：与上游线格式兼容的 DDS 消息定义、XTypes 元数据、底层包 C++ 布局 CRC 扩展及 XCDR1 测试样本（由 `bin/generate_idl.py --cpp <path>` 从 C++ 头文件生成，勿手工偏离上游布局）。
    - `protocol/rpc/`：构建在异步通道之上的 `RpcClient` 与租约管理 `LeaseClient`。
    - `protocol/remote.rs`：宇树 40 字节无线遥控器线格式帧编解码与输入滤波。
  - `src/robot/`：设备领域层，按机器人型号纵向聚合（`go2`、`b2`、`g1`、`h1`、`h2`、`r1`、`a2`、`as2`），包含跨机型标准服务 `robot/service/`（`audio`、`config`、`motion_switcher`）以及底层实时控制模板 `robot/low_level/` 与各机型 `low_level`。
- **并发与生命周期**：
  - 原生 DDS 实体的创建、读写、转换与销毁等阻塞操作必须在 Tokio 阻塞线程池中执行，禁止阻塞异步工作线程。
  - `ChannelFactory::with_interface` 内部修改环境变量，仅允许在单线程启动阶段、创建 Tokio 运行时或任何工作线程之前调用。
  - 详细覆盖矩阵与已知差异见 `docs/client-coverage.md`，验证与迁移背景见 `docs/verification.md`、`docs/migration.md`、`docs/loco-fsm.md`。

## Rust 编码原则

1. **模块组织一致**：单文件模块采用文件形式（例如仅含 `mod.rs` 的 `output/` 应写成 `output.rs`）；包含子模块或其他必要文件的非单文件模块统一采用目录模块形式（`<module>/mod.rs` 加同目录子文件），禁止混用 `<module>.rs` 与 `<module>/` 目录并存的风格。
2. **平展导入风格**：`use` 采用平展风格，每行只导入一个对象，禁止花括号分组（如 `use foo::{A, B};`）和通配导入（如 `use foo::*;`）。源码与测试遵循同一规则。
3. **精简直接**：优先采用精简、直接、可测试的实现。按职责拆分模块，消除重复逻辑和多余的中间层，避免为未实现的功能预设抽象或框架。
4. **Rust 工具链版本**：使用 Rust 最新稳定版（1.100.1，Edition 2024）。在能更清楚地表达意图时，积极采用该版本已稳定的语言特性，不引入 nightly 要求。
5. **注释规范**：当代码难以直观表达原因、约束或关键不变量时，添加简短的中文注释，避免逐行复述代码。
6. **排版与格式**：用空行合理分隔导入、类型、函数和逻辑步骤，统一使用 `rustfmt` 格式化。
7. **异步 I/O 优先**：代码中 I/O 以异步优先，切勿卡住主线程或异步工作线程。
8. **运行时基础设施集中管理**：所有与实际业务逻辑无关的通用帮助函数、常量和工具类型，统一放入 `src/runtime/` 目录模块，按功能命名子文件（例如调度 `runtime/schedule.rs`、集合 `runtime/collections.rs`、摘要 `runtime/digest.rs`、编解码 `runtime/codec.rs` 等）。

## 测试与验证

- 测试以内联 `#[cfg(test)] mod tests` 编写。
- 执行涉及原生 DDS 的测试前，必须将 `CYCLONEDDS_URI` 设为 `config/cyclonedds-loopback.xml` 的内容，避免自动绑定到真实机器人网卡。
- 变更完成后，在仓库根目录运行完整检查脚本：

```sh
sh bin/check.sh
```

该脚本会自动配置回环 `CYCLONEDDS_URI`，并依次执行 `cargo fmt --check`、`cargo clippy --locked --all-targets --all-features -- -D warnings`、`--all-features` 与 `--no-default-features` 测试，以及全部 11 个设备 feature 的独立编译检查。

## Git 提交规范

- 执行 `git commit` 提交代码时，必须编写专业、简洁、准确的**中文 Commit Log**。
- 延续仓库现有风格，建议使用 `类型（可选范围）：简明摘要` 格式（例如：`功能（g1）：补充运动控制接口`、`修复（rpc）：处理超时后的请求 ID 注销`、`重构（dds）：简化读取端缓存管理`、`文档：更新客户端覆盖说明`）。
