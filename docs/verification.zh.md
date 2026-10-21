# 验证状态

2026-10-21 完成从 `cyclonedds 3.0.2` 到直接使用 `cyclonedds-rust-sys 1.2.2` 的迁移验证。两个平台均使用 Rust/Cargo 1.99.1：

- macOS ARM64（`aarch64-apple-darwin`）。
- 本地 Podman 容器 `Rust` 内的 Debian 13.7 ARM64（`aarch64-unknown-linux-gnu`），工程路径为 `/home/redraiment/public/unitree-sdk2`。

修改前，独立的干净快照在 macOS 上通过原有 253 项单元测试和 3 个文档示例。迁移后保留这些测试，增加 13 项测试，覆盖原生资源、QoS、错误恢复、进程间通信和异步调度，其中一项是子进程测试入口。原有生成消息测试内部也增加了断言。

## 检查结果

两个平台均完整通过 `sh scripts/check.sh`：

| 检查 | 每个平台的结果 |
| --- | --- |
| `cargo fmt --check` | 通过 |
| `cargo clippy --locked --all-features --all-targets -- -D warnings` | 通过 |
| `cargo test --locked --all-features` | 266 项单元测试和 3 个文档示例通过 |
| `cargo test --locked --no-default-features` | 112 项单元测试和 3 个文档示例通过 |
| `cargo check --locked --no-default-features --features <device> --all-targets` | 全部 11 个设备／别名 feature 独立通过 |

Feature 矩阵为 `go2`、`go2w`、`b2`、`b2w`、`g1`、`g1d`、`h1`、`h2`、`r1`、`a2`、`as2`。不同 feature 的测试存在重叠，不能相加作为独立覆盖数量。子进程会单独打印一次测试结果，也不额外计入单元测试数量。文档示例以 `no_run,standalone_crate` 编译，不向机器人发送命令。

Linux 使用独立构建目录，避免与宿主机共享构建产物：

```sh
podman exec Rust sh -lc 'cd /home/redraiment/public/unitree-sdk2 && CARGO_TARGET_DIR=/tmp/unitree-sdk2-linux-target sh scripts/check.sh'
```

## 消息与行为兼容性

- 全部 72 种消息保留原字段声明、DDS 名称、TypeInformation 和 TypeMapping。原生 C 序列化结果与独立 XCDR1 测试样本逐字节比较，再解码并与原值核对；空值与默认值也参与验证。
- 每种类型都通过正式通道收发填充值和默认值；原有全类型测试仅创建 topic，现在已补上实际往返。
- 两个平台的常规测试都会启动独立进程，双向交换所有启用类型的填充值与默认值。另在 macOS 上使用迁移前未修改的 `cyclonedds 3.0.2` 传输实现作为对端，全部 72 种类型双向互通通过。临时基线只增加相同的测试代码，没有修补旧传输层；通过 `UNITREE_DDS_PEER_TEST_BINARY` 指定另一版本的测试可执行文件。
- 新增原生测试覆盖监听器／父实体／topic 生命周期、read 与 take 的样本状态、loan 归还、嵌套字符串与序列深拷贝、非标准布尔字节、畸形 CDR、NUL 拒绝、无效 UTF-8 有损解码，以及拒绝写入后恢复并精确传输 1 MiB 二进制数据。1 MiB 测试验证本地缓冲区所有权，不作为网络分片验证。
- QoS 测试覆盖原有 `reliable()` 的一秒默认阻塞上限、未设置策略的默认值、属性克隆隔离和传播标志、presentation／resource 策略及晚加入订阅者。已用旧实现实测确认：默认 durability service 保留一条，显式 `KeepLast(2)` 保留两条。
- 原有 CRC 样本、317 个类型明确的设备方法、RPC／租约约定、到达时间、取消、队列、回调、低层辅助接口及遥控器工具继续由原测试覆盖。
- 从已审计的 C++ 头文件重复生成后，221 个 Rust／元数据／CDR 文件的哈希完全一致。本次迁移未修改元数据和二进制测试样本。

## 异步阻塞专项

两项测试使用 Tokio **单线程运行时**，避免其他工作线程掩盖阻塞：

1. 为可靠模式的 `KeepAll` 读写端设置一条样本的资源上限，填满缓存后第二次写入确实在 CycloneDDS 中等待约 300 毫秒并返回原生超时错误。在此期间，10 毫秒定时任务必须持续执行。
2. 发送和接收的消息转换各有意耗时 300 毫秒。测试在第一次接收仍持有原生 loan 时取消接收，随后确认第二次接收得到完整原消息且只解码一次；两个转换阶段都要求定时任务继续运行。

断言要求实际工作耗时至少 250 毫秒，定时任务至少执行 10 次，最大调度间隔（含最后一次间隔）小于 150 毫秒。因此验证的是已知阻塞操作期间的调度进展，而非一次快速成功调用。可靠写入超时测试打印的 reader 缓存已满警告是预期结果。测试使用 domain 200／201，避免高 domain ID 对应的 UDP 端口越界。

切换到 domain 200／201 后的专项实测：

| 平台 | 原生写入超时耗时 | 写入期间定时次数 | 写入期间最大调度间隔 | 转换期间最大调度间隔 |
| --- | --- | --- | --- | --- |
| macOS ARM64 | 307 毫秒 | 21 | 16.8 毫秒 | 17.3 毫秒 |
| Debian ARM64 | 314 毫秒 | 23 | 16.6 毫秒 | 25.9 毫秒 |

源码审查同时确认：participant／topic／端点／监听器创建、缓存读取、转换、写入、loan 归还以及显式／隐式实体销毁均在 Tokio 阻塞线程池中执行。到达监听器在 DDS 自有线程运行并唤醒 Tokio 任务。这些验证覆盖实际测试路径，不代表在任意操作系统负载或阻塞线程池饱和时都有实时延迟保证。

## 依赖与边界

`cargo tree -i cyclonedds-rust-sys` 确认 SDK 直接依赖该绑定；锁文件和依赖图中不再包含 `cyclonedds` 与 `cyclonedds-derive`。原生 CycloneDDS 仍需要 C 工具链和 CMake。QoS、错误及自定义消息约定请从 `unitree_sdk2::dds` 导入，源代码层面的调整见[迁移说明](migration.zh.md)。

所有网络测试要求使用 `config/cyclonedds-loopback.xml` 的完整 XML，仅选择 `127.0.0.1` 并禁用组播。测试不在线程启动后修改进程环境变量。`ChannelFactory::with_interface` 的单线程启动限制保持不变。已开始的原生操作不能通过释放异步 future 中止；请在关闭 Tokio 前关闭资源。

未进行硬件或执行器测试。以上结果验证既有协议约定和本机 DDS 行为，不保证所有固件接受全部 API。字符串 NUL／UTF-8 限制及 C++／Python 差异仍见[迁移说明](migration.zh.md)和[客户端覆盖情况](client-coverage.zh.md)。
