# unitree-sdk2

Unitree SDK2 的异步 Rust 客户端与 DDS 消息类型。协议行为以 C++ SDK 为准，并在适用时补充 Python 独有的功能。不包含 RPC 服务端实现和电脑实体游戏手柄输入。

SDK 的协议逻辑与机器人业务逻辑使用 Rust 实现。SDK 通过 `cyclonedds-rust-sys` 直接调用原生 Eclipse CycloneDDS C 库，消息转换及传输资源管理由本 crate 实现。构建需要 CMake 和 C 编译器。

## 构建与链接

仓库内的 [`.cargo/config.toml`](.cargo/config.toml) 通过 `CYCLONEDDS_STATIC=1` 让 CycloneDDS 以静态库链接。产物是自我包含的可执行文件，可以直接拷贝到机器人上运行，不依赖目标机安装的 `libddsc.so`。

不能依赖上游的动态链接：`cyclonedds-rust-sys` 是库目标，其 `build.rs` 里的 `cargo:rustc-link-arg=-Wl,-rpath,...` 只作用于该包自己的目标，不会传播到本仓库的二进制。最终产物因此只记录了 `libddsc.so.11` 这个 SONAME，而没有指向 Cargo 构建目录的 rpath，运行时报：

```text
error while loading shared libraries: libddsc.so.11: cannot open shared object file: No such file or directory
```

切换链接模式（静态 ⇄ 动态）时必须先删掉 C 库构建目录，否则构建脚本会复用已存在的 `libddsc.so`，链接方式静默不变：

```sh
rm -rf target/*/build/cyclonedds-rust-sys
```

确实要用动态链接（例如复用系统安装的 CycloneDDS）时，移除该变量后需要把库目录加进加载路径再运行：Linux 用 `LD_LIBRARY_PATH`，macOS 用 `DYLD_LIBRARY_PATH`。

```sh
export LD_LIBRARY_PATH="$(dirname "$(find target/release/build -name 'libddsc.so.11' | head -1)")"
```

## 设备 feature

默认不启用任何设备。请启用所使用设备对应的 feature：

```toml
[dependencies]
unitree-sdk2 = { path = "../unitree-sdk2", features = ["g1"] }
```

| Feature | 接口 |
| --- | --- |
| `go2`, `go2w` | 运动控制、避障、机器人状态、配置、VUI、视频、UTrack |
| `b2`, `b2w` | 运动控制、机器人状态、配置、前后摄像头视频、Python 版 VUI |
| `g1`, `g1d` | 运动控制、机械臂动作、音频、AGV |
| `h1` | 运动控制与里程计 |
| `h2` | 运动控制与机械臂动作 |
| `h2x` | 复用 H2 客户端（上游仅提供低层示例） |
| `r1` | 运动控制与音频 |
| `a2`, `as2` | 运动控制与音频 |
| `all-robots` | 以上全部功能 |

轮式型号复用其上游对应设备的客户端模块。RPC、通道、运动模式切换、ROS 消息类型和运行时工具为共享功能。设备 IDL 模块仅由需要它们的设备 feature 启用。

## 启动时配置网络

在应用程序的启动环境中设置 `CYCLONEDDS_URI`。它接受内联的 CycloneDDS XML，也接受配置文件 URI，例如 `file:///absolute/path/cyclonedds.xml`。以下示例在启动应用前选择 `eth0`：

```sh
export CYCLONEDDS_URI='<CycloneDDS><Domain Id="any"><General><Interfaces><NetworkInterface name="eth0"/></Interfaces></General></Domain></CycloneDDS>'
```

请将 `eth0` 替换为连接机器人的网卡名称。CycloneDDS 首次创建 domain 时读取配置；加入已有 domain 的 participant 会复用该 domain 的配置。也可以在启动 XML 中为不同 domain 指定配置。未设置此变量时，CycloneDDS 使用默认的自动网卡选择。

`ChannelFactory::new(domain_id)` 使用上述启动配置。`ChannelFactory::with_qos(domain_id, qos)` 还接受 participant 和端点的 QoS 策略，但不负责配置网卡。请通过 `unitree_sdk2::transport::Qos`（或顶层重导出 `unitree_sdk2::Qos`）构建策略。SDK 直接使用 `cyclonedds-rust-sys`，不再依赖 `cyclonedds` 或 `cyclonedds-derive`。

也可以调用 `ChannelFactory::with_interface(domain_id, network_interface)`，生成所选 domain 的 XML 并立即覆盖 `CYCLONEDDS_URI`。它是返回 future 的普通函数：必须在单线程启动阶段、**创建 Tokio、DDS 或其他线程之前**调用，再在 Tokio 内等待该 future。不要在 `#[tokio::main]` 内调用。公开函数不要求调用者编写 `unsafe` 块，但内部的 `std::env::set_var` 仍要求其他线程不能访问环境变量。在 Unix 上违反这一要求可能导致未定义行为；SDK 无法强制保证这一前提。

```rust,no_run,standalone_crate
use unitree_sdk2::transport::ChannelFactory;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 单线程启动：在创建 Tokio 前设置环境变量。
    let initialization = ChannelFactory::with_interface(0, "eth0");
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async move {
        let factory = initialization.await?;
        // 在此创建订阅者和客户端。
        factory.close().await
    })?;
    Ok(())
}
```

该方法替换整个配置，不合并已有设置。它影响当前进程及随后继承其环境的子进程，不改变父 shell 或持久化系统设置。取消 future、初始化失败或关闭工厂都不会恢复原值；初始化完成前应保持配置不变。已有 domain 保留原来的配置。如需为多个 domain 使用不同网卡，请通过完整的启动 XML 配合 `ChannelFactory::new(domain_id)` 实现。

## 读取机器人状态

以下示例只订阅状态，不发送运动指令。请先在启动环境中配置本地网络接口，再在 Tokio 运行时中执行。

```rust,no_run,standalone_crate
# #[cfg(feature = "g1")]
# async fn example() -> unitree_sdk2::Result<()> {
use unitree_sdk2::transport::ChannelFactory;
use unitree_sdk2::protocol::idl::hg::LowState;

let factory = ChannelFactory::new(0).await?;
let subscriber = factory.subscriber::<LowState>("rt/lowstate").await?;
let state = subscriber.recv().await?;
let valid_crc = state.verify_crc();
# let _ = valid_crc;
subscriber.close().await?;
factory.close().await?;
# Ok(())
# }
```

`ChannelFactory` 显式持有 DDS participant 的所有权。相关客户端可以通过传递或克隆工厂来共享它，无需可变的全局单例。主题名称和 DDS 类型名称保持与上游一致。

## 服务客户端

```rust,no_run,standalone_crate
# #[cfg(feature = "g1")]
# async fn example(factory: &unitree_sdk2::transport::ChannelFactory) -> unitree_sdk2::Result<()> {
use std::time::Duration;
use unitree_sdk2::robot::g1::loco::LocoClient;

let client = LocoClient::connect(factory).await?;
client.transport().set_timeout(Duration::from_secs(2));
let fsm_id = client.get_fsm_id().await?;
# let _ = fsm_id;
# Ok(())
# }
```

客户端提供类型明确的方法，并共享 `RpcClient` 传输层。需要上游数值错误码时，可调用 `Error::code()`。二进制图像和 PCM 载荷保留为字节数据。JSON 字符串转义和类型化响应解析使用 Serde。

可以通过 `RpcClient::with_lease` 附加租约。`LeaseClient::connect` 接受显式的持有者上下文（上游约定为 `hostname/service/pid`），以服务端返回的微秒租期的 30% 为间隔续租；当服务端报告租约已不存在时，重新申请租约。释放最后一个租约句柄或调用 `close` 即可停止续租。

## 可运行示例

上游 C++ 与 Python 仓库的全部 example 都已按本项目规范迁移为 `src/bin/` 下的独立二进制（共 75 个），不使用 `examples/`。每个 bin 都在 `Cargo.toml` 中登记 `[[bin]]` 与 `required-features`，未启用对应机型 feature 时会自动跳过编译，因此单机型构建、`--no-default-features` 与 `cargo test` 都不受其它机型影响。

逐条清单（含上游对应路径）见 [`docs/目录结构.md`](docs/目录结构.md) 的 `src/bin/` 一节。常用入口：

```bash
cargo run --bin remote_decode                            # 解码全零遥控帧（无需 DDS）
cargo run --features go2 --bin go2_low_level             # Go2 低层关节正弦摆动
cargo run --features go2 --bin go2_sport                 # Go2 运动服务命令行
cargo run --features g1 --bin g1_lowstate                # 订阅 rt/lowstate 并打印首帧
cargo run --features g1 --bin g1_loco                    # G1 运动服务命令行
cargo run --features g1 --bin g1_low_level_ankle_swing   # G1 踝关节摆动
cargo run --features h1 --bin h1_low_level_27dof         # H1 27 自由度低层示例
cargo run --features h2 --bin h2_low_level_dual_arm      # H2 双臂 motion.seq 播放
cargo run --features r1 --bin r1_a7_wrist_swing          # R1 A7 腕关节摆动
```

运行约定：

- 需要 DDS 的示例统一由 `CYCLONEDDS_URI` 指定网卡，不再接受 `argv[1]` 网卡参数（见「启动时配置网络」）。
- 高层示例用 `--<命令>[=参数]` 依次执行，例如 `cargo run --features g1 --bin g1_loco -- --damp --stand_up`。
- 低层示例会先尝试把运动服务切到 Release Mode；请确认机器人周围无障碍物，并准备好急停。
- 低层示例统一为「2 ms 单异步循环」：读取最新 `LowState`、计算指令、发布 `LowCmd`，取代上游「写指令线程 + 控制线程」的双线程结构，行为与上游一致。

## 异步执行与生命周期

所有网络等待、休眠和用户回调均使用 Tokio。原生 DDS 实体的创建、缓存读取、写入与销毁在 Tokio 阻塞线程池中执行，不阻塞异步工作线程。原生 DDS 接收回调负责验证未读样本、记录到达时间并通知等待中的任务。通过跟踪样本状态，延迟接收不会刷新旧消息的到达时间；即使接收操作抢先于原生回调执行，也能记录新消息的到达。

RPC future 被释放或超时后，会立即注销其请求 ID。克隆的客户端支持并发调用和乱序响应。接收操作取消后，正在执行的原生操作已取出的样本仍会保留。关闭接收端或回调订阅时，会等待这些接收操作结束。最后一个共享所有者释放后，原生资源才完成销毁；并发写入或原生回调可能在 `close` 返回后短暂保留所有权。请在关闭运行时之前完成未结束的操作，并关闭所有句柄。释放句柄会在创建资源时捕获的运行时上安排销毁任务，因此该运行时必须仍在运行。

`protocol::remote` 对机器人的 40 字节 `wireless_remote` 数据进行编解码，并包含与 C++ 一致的按键边沿检测和摇杆轴平滑处理。Tokio 的 `oneshot`、`JoinHandle` 和同步原语替代了上游自定义的 future／线程封装。`runtime` 提供有界异步队列（`runtime::collections`）、周期任务与频率采样（`runtime::schedule`）及通用摘要算法（`runtime::digest`），且不进行同步控制台输出。

## 验证

测试以内联 `#[cfg(test)] mod tests` 的形式编写；没有将上游示例或测试程序直接移植为测试套件。

请在 crate 根目录执行以下命令。原生测试要求 `CYCLONEDDS_URI` 的内容与 `tests/fixtures/cyclonedds-loopback.xml` 一致，并在创建 participant 前检查配置，避免未配置的测试自动选择机器人网卡。`cargo xtask check` 会自动设置该配置，并检查每个设备 feature。

```sh
export CYCLONEDDS_URI="$(cat tests/fixtures/cyclonedds-loopback.xml)"
cargo test --all-features
cargo test --no-default-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```

维护者需要先初始化上游子模块（`git submodule update --init --recursive`）。重新生成消息绑定用 `cargo xtask generate-idl`（默认读取 `providers/unitree_sdk2`，`--cpp` 可覆盖，`--cpp-crc` 额外编译上游 C++ 导出 CRC 内存布局夹具），生成后 `git status --porcelain` 应为空。

测试套件将所有 DDS 消息编码与独立的二进制测试样本进行比较，校验由 C++ 类型计算得到的 CRC，捕获设备 API 请求，并验证 RPC 取消、超时、失败和响应分发。DDS 本机测试验证真实的发布／订阅传输。硬件行为仍需针对目标机器人及其固件进行验证。

## 致谢与依赖许可

感谢宇树科技开源的 C++ 与 Python SDK——本项目的消息定义、XTypes 元数据、协议常量与部分移植行为来源于此；DDS 传输依赖 Eclipse CycloneDDS。本实现为独立开发，与宇树科技无隶属或背书关系。

| 依赖 | 许可证 | 备注 |
| --- | --- | --- |
| [`unitree_sdk2`](https://github.com/unitreerobotics/unitree_sdk2) | BSD 3-Clause | Copyright (c) 2016-2023 HangZhou YuShu TECHNOLOGY CO.,LTD. ("Unitree Robotics") |
| `unitree_sdk2` 中的 `include/unitree/dds_wrapper` 子树 | BSD 3-Clause | Copyright (c) 2025, Unitree Robotics Co., Ltd. |
| [`unitree_sdk2_python`](https://github.com/unitreerobotics/unitree_sdk2_python) | BSD 3-Clause | Copyright (c) 2016-2024 HangZhou YuShu TECHNOLOGY CO.,LTD. ("Unitree Robotics") |
| [Eclipse CycloneDDS](https://github.com/eclipse-cyclonedds/cyclonedds)（经 `cyclonedds-src`） | EPL-2.0 或 EDL-1.0 | 本项目按 EDL-1.0 使用；Copyright (c) 2006-2022 ZettaScale Technology and others |
| `itoa`、`libc`、`proc-macro2`、`quote`、`serde`、`serde_core`、`serde_derive`、`serde_json`、`syn`、`thiserror`、`thiserror-impl` | MIT 或 Apache-2.0 | 见各 crate 仓库 |
| `pin-project-lite` | Apache-2.0 或 MIT | 见 crate 仓库 |
| `tokio`、`tokio-macros`、`cyclonedds-rust-sys` | MIT | 见各 crate 仓库 |
| `memchr` | Unlicense 或 MIT | 见 crate 仓库 |
| `unicode-ident` | (MIT 或 Apache-2.0) 且 Unicode-3.0 | 见 crate 仓库 |

完整版本清单见 `Cargo.lock`。两个上游仓库的完整许可条款随子模块一同检出，位于 `providers/unitree_sdk2/LICENSE` 与 `providers/unitree_sdk2_python/LICENSE`。本 crate 不链接或附带宇树预编译的 C++ 库和 Python 共享库。

## 许可证

本项目代码采用 GNU Affero General Public License 第 3 版或更新版本（SPDX：`AGPL-3.0-or-later`）授权，完整条款见根目录 [LICENSE](LICENSE)。

这是一个 copyleft 许可证：分发修改后的版本时需一并提供对应源码；根据第 13 条，若把修改后的版本作为网络服务提供给他人使用，也需向这些用户提供修改版的对应源码。

从上游以 BSD 3-Clause 引入的消息定义、元数据与协议行为，其原始版权声明不因本项目采用 AGPL 而改变，归属见上表。闭源分发或嵌入产品前，请先确认 AGPL 的源码提供义务与你的分发方式相容。
