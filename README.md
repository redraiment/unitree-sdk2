# unitree-sdk2

Async Rust clients and DDS messages for Unitree SDK2. The C++ SDK is the protocol authority; Python-only functionality is included where applicable. RPC server implementations and desktop gamepad input are excluded.

The SDK's protocol and robot logic is Rust. The SDK calls the native Eclipse CycloneDDS C library through `cyclonedds-rust-sys`; message conversion and transport ownership are implemented in this crate. Building requires CMake and a C compiler.

## Device features

No device is enabled by default. Enable the device you use:

```toml
[dependencies]
unitree-sdk2 = { path = "../unitree-sdk2", features = ["g1"] }
```

| Feature | Interfaces |
| --- | --- |
| `go2`, `go2w` | Sport, obstacle avoidance, robot state, configuration, VUI, video, UTrack |
| `b2`, `b2w` | Sport, robot state, configuration, front/back video, Python VUI |
| `g1`, `g1d` | Locomotion, arm actions, audio, AGV |
| `h1` | Locomotion and odometry |
| `h2` | Locomotion and arm actions |
| `r1` | Locomotion and audio |
| `a2`, `as2` | Sport and audio |
| `all-robots` | All of the above |

Wheel variants reuse their upstream device's client modules. RPC, channel, motion-switcher, ROS message types, and runtime utilities are shared. Device IDL modules are enabled only by devices that need them.

## Configure the network at startup

Set `CYCLONEDDS_URI` in the application's launch environment. It accepts inline CycloneDDS XML or a configuration file URI such as `file:///absolute/path/cyclonedds.xml`. For example, select `eth0` before starting the application:

```sh
export CYCLONEDDS_URI='<CycloneDDS><Domain Id="any"><General><Interfaces><NetworkInterface name="eth0"/></Interfaces></General></Domain></CycloneDDS>'
```

Replace `eth0` with the interface connected to your robot. CycloneDDS reads this configuration when it first creates a domain; participants in an existing domain reuse that domain's configuration. Domain-specific settings can be supplied in the startup XML. If the variable is unset, CycloneDDS uses its default automatic network selection.

`ChannelFactory::new(domain_id)` uses this startup configuration. `ChannelFactory::with_qos(domain_id, qos)` additionally accepts participant and endpoint QoS policies; it does not configure network interfaces. Use `unitree_sdk2::dds::Qos` to build policies. The SDK calls CycloneDDS directly through `cyclonedds-rust-sys`, without the `cyclonedds` or `cyclonedds-derive` crates.

Alternatively, `ChannelFactory::with_interface(domain_id, network_interface)` generates XML and immediately replaces `CYCLONEDDS_URI` for the selected domain. It is a regular function returning a future: call it during single-threaded startup, **before creating Tokio, DDS, or other threads**, then await the future inside Tokio. Do not call it inside `#[tokio::main]`. The public function needs no `unsafe` block; the internal `std::env::set_var` still requires that other threads cannot access the environment. Violating this requirement on Unix can cause undefined behavior; the SDK cannot enforce it.

```rust,no_run,standalone_crate
use unitree_sdk2::channel::ChannelFactory;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Single-threaded startup: set the environment before creating Tokio.
    let initialization = ChannelFactory::with_interface(0, "eth0");
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async move {
        let factory = initialization.await?;
        // Create subscribers and clients here.
        factory.close().await
    })?;
    Ok(())
}
```

This replaces the entire configuration rather than merging it. It affects the current process and children subsequently inheriting its environment; it does not change the parent shell or persistent system settings. The value is not restored on future cancellation, initialization failure, or factory closure. Keep it unchanged until initialization finishes. Existing domains retain their previous configuration. For several domains with different interface settings, use a combined startup XML with `ChannelFactory::new(domain_id)`.

## Read robot state

This example subscribes without commanding motion. Run it inside a Tokio runtime after configuring the local network interface in the launch environment.

```rust,no_run,standalone_crate
# #[cfg(feature = "g1")]
# async fn example() -> unitree_sdk2::Result<()> {
use unitree_sdk2::{channel::ChannelFactory, idl::hg::LowState};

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

`ChannelFactory` owns its participant explicitly. Pass or clone it for related clients; no mutable global singleton is required. Topic names and DDS type names are preserved.

## Service clients

```rust,no_run,standalone_crate
# #[cfg(feature = "g1")]
# async fn example(factory: &unitree_sdk2::channel::ChannelFactory) -> unitree_sdk2::Result<()> {
use std::time::Duration;
use unitree_sdk2::robots::g1::loco::LocoClient;

let client = LocoClient::connect(factory).await?;
client.transport().set_timeout(Duration::from_secs(2));
let fsm_id = client.get_fsm_id().await?;
# let _ = fsm_id;
# Ok(())
# }
```

Clients expose typed methods and a shared `RpcClient` transport. Use `Error::code()` when numeric upstream error codes are needed. Binary image and PCM payloads remain bytes. JSON string escaping and typed responses use Serde.

A lease can be attached through `RpcClient::with_lease`. `LeaseClient::connect` takes an explicit owner context (upstream convention: `hostname/service/pid`), renews every 30% of the server's microsecond term, and reacquires when the server reports that the lease no longer exists. Drop the last lease handle or call `close` to stop renewal.

## Asynchronous execution and lifecycle

All network waits, sleeps, and user callback execution use Tokio. Native DDS creation, cache drains, writes, and destruction execute on Tokio's blocking pool; they do not block async workers. Native DDS receive callbacks validate unread samples, record arrival times, and signal waiting tasks. Sample-state tracking prevents a delayed receive from refreshing an old message's arrival time, while a receive that wins the race with its native callback still records the new message.

Dropped or timed-out RPC futures immediately unregister their request IDs. Cloned clients support concurrent calls and out-of-order replies. A cancelled receive preserves samples taken by an in-flight native operation. Closing a subscriber or subscription waits for these receive operations to finish. Native teardown completes when the last shared owner is released; concurrent writes or native callbacks can briefly retain an owner after `close` returns. Finish outstanding operations and close all handles before shutting down the runtime. Dropping handles schedules teardown on the captured runtime, which must still be running.

`utils::joystick` decodes and encodes the robot's 40-byte `wireless_remote` data, including C++ button edges and axis smoothing. Tokio `oneshot`, `JoinHandle`, and synchronization primitives replace the upstream custom future/thread wrappers. `utils` also contains bounded queues, periodic tasks, and frequency sampling without synchronous console output.

## Verification

Tests are inline `#[cfg(test)] mod tests`; upstream example/test programs are not ported as the test suite.

Run the following commands from the crate root. Native tests require the exact supplied loopback XML in `CYCLONEDDS_URI` and check it before creating any participant. This prevents unconfigured tests from selecting a robot interface. `sh scripts/check.sh` sets this configuration automatically and also checks every device feature.

```sh
export CYCLONEDDS_URI="$(cat config/cyclonedds-loopback.xml)"
cargo test --all-features
cargo test --no-default-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```

The suite compares all DDS message encodings against independent binary fixtures, checks CRC values produced using the C++ classes, captures device API requests, and exercises RPC cancellation, timeout, failure, and response routing. Local DDS tests exercise actual publisher/subscriber transport. Hardware behavior still requires validation against the target robot and its firmware.

See [client coverage](docs/client-coverage.md) for API coverage and known C++/Python differences.
