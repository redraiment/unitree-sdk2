# Verification status

Verified against the assembled Rust crate on 2026-10-20, including the startup interface constructor. All checks below passed. Earlier isolated harness results have been superseded by these full-project checks. `sh scripts/check.sh` sets `CYCLONEDDS_URI` to the supplied loopback XML before launching Cargo and runs the test and feature checks.

## Build and test results

| Check | Result |
| --- | --- |
| `cargo check --offline --all-features --all-targets` | Passed |
| `cargo clippy --offline --all-features --all-targets -- -D warnings` | Passed |
| `cargo test --offline --all-features` | 253 unit tests and 3 documentation examples passed |
| `cargo test --offline --no-default-features` | 99 unit tests and 3 documentation examples passed |
| `cargo fmt --check` | Passed |
| `cargo check --no-default-features --features <device> --all-targets` | All 11 device/alias features passed independently |

The feature matrix covers `go2`, `go2w`, `b2`, `b2w`, `g1`, `g1d`, `h1`, `h2`, `r1`, `a2`, and `as2`. The no-device run and device runs overlap; their test counts should not be added as distinct tests.

Documentation examples are compiled separately using `no_run,standalone_crate`. This preserves compilation checks without running robot-facing examples or loading the native DDS library through Rustdoc's merged executable on macOS.

## Coverage

- All 72 DDS message types: field layout, integer widths, fixed arrays, CDR fixtures, original type names, and actual native metadata acceptance through the production factory. Every type creates and closes a real DDS publisher.
- CRC16 and CRC32: independent vectors and four populated-message checksums generated from the actual C++ classes. Low-level command defaults, orientation predicates, joint indices, and remote timeout behavior are tested.
- All 317 typed device behavior methods: 99 client contract tests, plus four shared JSON tests, verify API IDs, payload fields, no-reply behavior, binary payloads, return statuses, numeric conversions, object shapes, null collections, and C++ error precedence.
- RPC and leases: 20 deterministic tests plus a real DDS readiness-probe/request/reply test cover cancellation, zero-as-infinite timeout, concurrent and out-of-order responses, raw error payloads, retry limits, lease application, renewal, reset, and closure.
- Channels: 18 tests cover domain/interface XML generation, attribute escaping and invalid-name rejection, startup configuration checks, shared domain ownership across factories, Request/Response Unicode and full-byte-range payloads, nested Go2/HG commands and CRC, arrival-before/after-listener ordering, batches over 256 messages, dispose notifications, cancellation without sample loss, queue eviction, callback failure, and cleanup.
- Go2 convenience publisher/subscriber: real command publication, CRC preparation, and latest-state delivery.
- Runtime utilities: bounded queues, task shutdown, frequency sampling, and the Unitree wireless remote packet codec and controls.

Native tests require `CYCLONEDDS_URI` to contain the exact XML from `config/cyclonedds-loopback.xml` before the test process starts. They check this requirement before creating a participant, preventing automatic selection of a robot interface when configuration is missing. The XML selects only `127.0.0.1` and disables multicast. The parallel unit tests never mutate process environment variables. They require permission to bind local UDP sockets in a sandbox. The callback-panic test intentionally panics inside its callback and verifies shutdown; that expected panic is not a test failure.

A separate temporary executable depending on the production crate verified `ChannelFactory::with_interface` in single-threaded startup before creating Tokio. It checked immediate environment replacement, invalid-input preservation of the existing value, an owned `Send` future independent of the borrowed interface name, and retention of the value when the future is dropped. Actual Request messages round-tripped through `lo0` on domain 142, and factory closure retained the environment value. A second process verified that a nonexistent interface containing XML metacharacters was parsed correctly and returned a DDS error without restoring the environment. These smoke checks were run separately from the parallel test runner; no environment mutation occurred after starting Tokio or DDS threads.

## Dependencies and limits

The user approved `serde` with `derive` and `serde_json`. The SDK now uses only the public `cyclonedds` transport API. Its direct `cyclonedds-rust-sys` dependency and native domain calls have been removed; that crate remains solely as a transitive dependency of `cyclonedds`, as confirmed by `cargo tree -i cyclonedds-rust-sys`. Interface configuration is supplied through `CYCLONEDDS_URI`, either in the launch environment or by `ChannelFactory::with_interface` during single-threaded startup. The ordinary public signature wraps an internal `unsafe` environment mutation; callers must honor the documented startup restriction. Tests do not establish safety for concurrent environment access. Desktop gamepad input was explicitly excluded.

SDK logic is implemented in Rust; the chosen CycloneDDS transport uses the native C library. No hardware or actuator test has been run. Firmware behavior and deployment on the target robot still require hardware validation. The `cyclonedds` string API's embedded-NUL/invalid-UTF-8 limitations are documented in [migration.md](migration.md). C++/Python differences and preserved suspected upstream defects are documented in [client-coverage.md](client-coverage.md).
