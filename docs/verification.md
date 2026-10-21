# Verification status

Verified on 2026-10-21 after replacing `cyclonedds 3.0.2` with direct `cyclonedds-rust-sys 1.2.2` bindings. Both platforms use Rust/Cargo 1.99.1:

- macOS ARM64 (`aarch64-apple-darwin`).
- Debian 13.7 ARM64 (`aarch64-unknown-linux-gnu`) in the local Podman container `Rust`, with this repository mounted at `/home/redraiment/public/unitree-sdk2`.

Before modification, a clean snapshot passed all 253 existing unit tests and 3 documentation examples on macOS. Existing tests remain in the migrated suite; 13 additional tests cover native ownership, QoS, error recovery, process boundaries, and asynchronous scheduling. One of these is the child-process test entry point. Assertions were strengthened inside the existing generated message tests as well.

## Results

`sh scripts/check.sh` passed on both platforms:

| Check | Result on each platform |
| --- | --- |
| `cargo fmt --check` | Passed |
| `cargo clippy --locked --all-features --all-targets -- -D warnings` | Passed |
| `cargo test --locked --all-features` | 266 unit tests and 3 documentation examples passed |
| `cargo test --locked --no-default-features` | 112 unit tests and 3 documentation examples passed |
| `cargo check --locked --no-default-features --features <device> --all-targets` | All 11 device/alias features passed independently |

The feature matrix is `go2`, `go2w`, `b2`, `b2w`, `g1`, `g1d`, `h1`, `h2`, `r1`, `a2`, and `as2`. Feature test counts overlap and are not distinct coverage totals. The subprocess prints its own one-test summary, which is not an additional unit test. Documentation examples compile with `no_run,standalone_crate` and do not command a robot.

Linux checks use a separate target directory to avoid sharing host build products:

```sh
podman exec Rust sh -lc 'cd /home/redraiment/public/unitree-sdk2 && CARGO_TARGET_DIR=/tmp/unitree-sdk2-linux-target sh scripts/check.sh'
```

## Message and behavior compatibility

- All 72 message types retain their original field declarations, DDS names, TypeInformation and TypeMapping bytes. Native C serialization is compared byte-for-byte with independent XCDR1 fixtures, then decoded and compared with the original values. Empty/default values are also checked.
- Every type now sends and receives both populated and default values through the production channels. This extends the earlier all-type test, which only created topics.
- Independent processes exchange all enabled types in both directions, using populated/default samples. This runs as part of normal tests on both platforms. A separate macOS run used the unchanged pre-migration `cyclonedds 3.0.2` implementation as the peer: all 72 types passed in both directions. The same test source was added to the temporary baseline snapshot; the baseline transport was not patched. `UNITREE_DDS_PEER_TEST_BINARY` selects the alternate test executable.
- New native regressions cover listener/parent/topic ownership, read-versus-take sample state, loan return, nested string/sequence deep copies, noncanonical boolean bytes, malformed CDR, NUL rejection, lossy UTF-8 decoding, and exact 1 MiB binary payloads after a rejected write. The 1 MiB case checks local buffer ownership, not network fragmentation.
- QoS regressions check the original one-second `reliable()` timeout, unset-policy defaults, property clone independence and propagation, presentation/resource settings, and transient-local late joining. The old implementation was separately measured to confirm that default durability service retains one sample and explicit `KeepLast(2)` retains two.
- Existing CRC fixtures, 317 typed device methods, RPC/lease contracts, arrival timestamps, cancellation, queues, callbacks, low-level helpers, and remote-control utilities remain covered by the original suite.
- Re-running the message generator from the audited C++ headers reproduced all 221 generated Rust, metadata, and CDR files byte-for-byte. Metadata and fixture files were not changed by this migration.

## Asynchronous blocking checks

Two tests use Tokio's **single-thread runtime**, so other worker threads cannot conceal blocking:

1. A reliable `KeepAll` reader/writer with a one-sample resource limit fills its history. The second write really waits in CycloneDDS for approximately 300 ms and returns the native timeout error. A concurrent 10 ms ticker must continue making progress throughout that interval.
2. Message conversion deliberately takes 300 ms on both write and read. The test cancels the first receive while it owns a native loan, then verifies that the next receive gets the original sample and decoding happened exactly once. The ticker must continue during both conversions.

The tests require at least 250 ms of measured work, at least 10 timer ticks, and a maximum scheduling gap below 150 ms, including the final gap. This verifies scheduler progress during known blocking work, not just a fast successful operation. The native writer warning about a full local reader is expected in the timeout test. Test domains 200/201 avoid the UDP port boundary reached by high DDS domain IDs.

Measured focused runs after selecting domains 200/201:

| Platform | Native write timeout | Timer ticks during write | Maximum gap during write | Maximum gap during conversions |
| --- | --- | --- | --- | --- |
| macOS ARM64 | 307 ms | 21 | 16.8 ms | 17.3 ms |
| Debian ARM64 | 314 ms | 23 | 16.6 ms | 25.9 ms |

Source review also confirms that participant/topic/endpoint/listener creation, cache drains, conversions, writes, loan return, and explicit/implicit entity destruction run on Tokio's blocking pool. Arrival listeners execute on DDS-owned threads and wake Tokio tasks. The tests establish these exercised paths; they are not a real-time latency guarantee under arbitrary operating-system load or blocking-pool saturation.

## Dependencies and limits

`cargo tree -i cyclonedds-rust-sys` shows a direct dependency from this SDK. `cyclonedds` and `cyclonedds-derive` are absent from the lock file and dependency graph. Native CycloneDDS still requires a C toolchain and CMake. Import QoS, error, and custom-message contracts from `unitree_sdk2::dds`; see [migration.md](migration.md) for source-level changes.

All network tests require the exact XML in `config/cyclonedds-loopback.xml`, select only `127.0.0.1`, and disable multicast. Tests do not change process environment variables after starting threads. The startup-only restrictions on `ChannelFactory::with_interface` remain unchanged. Already-started native work cannot be cancelled by dropping its async future; close resources before shutting down Tokio.

No hardware or actuator test was run. These results verify the existing protocol contracts and local DDS behavior, not every firmware's acceptance of every API. String NUL/UTF-8 limitations and C++/Python differences remain documented in [migration.md](migration.md) and [client-coverage.md](client-coverage.md).
