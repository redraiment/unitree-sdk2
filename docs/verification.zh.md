# 验证状态

已于 2026-10-20 对完整 Rust crate 进行验证，包含启动时指定网卡的构造接口，以下检查全部通过。早期隔离测试工程的结果已由这些完整工程检查结果取代。`sh scripts/check.sh` 会在启动 Cargo 前将 `CYCLONEDDS_URI` 设置为提供的回环 XML，并执行测试及 feature 检查。

## 构建与测试结果

| 检查 | 结果 |
| --- | --- |
| `cargo check --offline --all-features --all-targets` | 通过 |
| `cargo clippy --offline --all-features --all-targets -- -D warnings` | 通过 |
| `cargo test --offline --all-features` | 253 项单元测试和 3 个文档示例通过 |
| `cargo test --offline --no-default-features` | 99 项单元测试和 3 个文档示例通过 |
| `cargo fmt --check` | 通过 |
| `cargo check --no-default-features --features <device> --all-targets` | 全部 11 个设备／别名 feature 独立检查通过 |

Feature 矩阵覆盖 `go2`、`go2w`、`b2`、`b2w`、`g1`、`g1d`、`h1`、`h2`、`r1`、`a2` 和 `as2`。无设备配置与各设备配置的测试存在重叠，不能将这些数量相加视为独立测试总数。

文档示例使用 `no_run,standalone_crate` 分别编译。这既保留了编译检查，也避免实际运行面向机器人的示例，或在 macOS 上通过 Rustdoc 合并生成的可执行程序加载原生 DDS 库。

## 覆盖范围

- 全部 72 个 DDS 消息类型：验证字段布局、整数位宽、固定数组、CDR 测试样本、原始类型名称，以及通过正式实现的工厂进行原生元数据注册。每个类型都实际创建并关闭一个 DDS publisher。
- CRC16 和 CRC32：使用独立测试向量，以及基于实际 C++ 类型生成的四个已填充消息校验和进行比对。同时测试底层命令默认值、姿态判定、关节索引和遥控器超时行为。
- 全部 317 个类型明确的设备业务方法：通过 99 项客户端契约测试和 4 项共享 JSON 测试，核对 API ID、载荷字段、无需回复行为、二进制载荷、返回状态、数值转换、对象结构、null 集合，以及 C++ 的错误处理优先级。
- RPC 与租约：20 项确定性测试加 1 项真实 DDS 就绪探测／请求／响应测试，覆盖取消、零超时表示无限等待、并发和乱序响应、原始错误载荷、重试次数限制、租约申请、续租、重置及关闭。
- 通道：18 项测试覆盖 domain／网卡 XML 生成、属性转义、无效名称拒绝、启动配置检查、多个工厂共享 domain 的所有权、Request／Response 的 Unicode 与全字节取值范围载荷、嵌套 Go2／HG 命令及 CRC、到达记录与监听器的先后顺序、超过 256 条消息的批次、dispose 通知、取消时不丢失样本、队列淘汰、回调失败和资源清理。
- Go2 便捷发布／订阅接口：验证真实命令发布、CRC 准备和最新状态交付。
- 运行时工具：验证有界队列、任务关闭、频率采样，以及宇树无线遥控器数据包的编解码与控制状态处理。

原生测试要求在测试进程启动前，将 `CYCLONEDDS_URI` 设置为 `config/cyclonedds-loopback.xml` 的完整 XML 内容，并在创建 participant 前检查这一条件，防止缺少配置时自动选择机器人网卡。该 XML 仅选择 `127.0.0.1` 并禁用组播。并行单元测试不会修改进程环境变量。在沙箱环境下，需要允许绑定本地 UDP 套接字。回调 panic 测试会故意在回调内触发 panic，并验证关闭行为；这一预期 panic 不代表测试失败。

另外使用依赖正式 crate 的临时可执行程序，在创建 Tokio 前的单线程启动阶段验证了 `ChannelFactory::with_interface`：环境变量立即覆盖，无效输入保留已有值，返回的 future 具有所有权并满足 `Send`、不依赖传入网卡名称的借用，以及释放 future 后配置仍然保留。通过 `lo0` 在 domain 142 上完成了真实 Request 消息收发，并确认关闭工厂后环境变量仍保留。第二个进程验证了含 XML 特殊字符的不存在网卡名称能正确解析，并返回 DDS 错误且不恢复环境变量。这些冒烟检查与并行测试运行器分开执行；启动 Tokio 或 DDS 线程后均未修改环境变量。

## 依赖与限制

用户已批准启用 `derive` 的 `serde` 和 `serde_json`。SDK 现在仅使用公开的 `cyclonedds` 传输 API，已移除对 `cyclonedds-rust-sys` 的直接依赖及原生 domain 调用。经 `cargo tree -i cyclonedds-rust-sys` 确认，该 crate 仅作为 `cyclonedds` 的传递依赖保留。网卡配置通过 `CYCLONEDDS_URI` 提供，可以在启动环境中设置，也可以在单线程启动阶段调用 `ChannelFactory::with_interface`。普通公开签名封装了内部的 `unsafe` 环境变量修改；调用者必须遵守文档中的启动阶段限制。这些测试不能证明并发访问环境变量时的安全性。电脑实体游戏手柄输入已按要求排除。

SDK 逻辑使用 Rust 实现，所选的 CycloneDDS 传输层使用原生 C 库。尚未进行硬件或执行器测试，固件行为及在目标机器人上的部署仍需实机验证。`cyclonedds` 字符串 API 对嵌入 NUL 和无效 UTF-8 的限制，见[迁移说明](migration.zh.md)。C++／Python 差异以及保留的疑似上游缺陷，见[客户端覆盖情况](client-coverage.zh.md)。
