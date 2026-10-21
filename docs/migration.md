# Migration contract

## Source precedence

C++ headers and the bundled x86_64 archive are authoritative. Inline C++ clients are translated directly. For declaration-only clients, archive symbols/disassembly verify API registration, overload selection (reply versus no reply), field names, and special return values; Python supplies complementary readable implementations. The Rust crate does not link the Unitree archive.

The audited source revisions are `unitree_sdk2` at `d1abf001220d3e5f59e00a0c4aaa595e00089a4a` and `unitree_sdk2_python` at `814556d15970dd2ecf1c9984e845ca02ab07e206`. Regenerate message bindings and fixtures after reviewing upstream schema changes with `python3 scripts/generate_idl.py --cpp ../unitree_sdk2 --cpp-crc`; this maintenance command requires a C++ compiler, but ordinary Cargo builds do not.

The native SDK's custom futures, threads, synchronization, singletons, logging infrastructure, filesystem helpers, and JSON plumbing are implementation infrastructure. Their Rust counterparts are Tokio tasks/channels, explicitly owned participants, standard containers, and Serde. No process-global singleton, synchronous file logger, timerfd thread, Python module loader, or RPC server framework is introduced.

The user's requested exclusion also covers desktop gamepads; only the Unitree 40-byte remote-control protocol is implemented.

## Wire data

All 64 public C++ DDS types plus the 8 RPC types are represented. Names, integer widths, fixed array dimensions, field order, XTypes TypeInformation, and TypeMapping bytes are preserved. Rust identifiers use standard naming conventions; DDS type names retain their original namespaces and underscores. Shared ROS types live in `idl::ros2`.

CDR is the DDS serialization format. Low-level CRCs instead cover the C++ ABI-layout bytes, including padding, excluding the final checksum word. These are distinct formats. CRC code explicitly builds the upstream little-endian layouts without using unsafe Rust struct reinterpretation. Four filled-message CRC fixtures are computed by compiling the actual C++ message classes and checksum routine.

`Default` mirrors C++ zero constructors. Device convenience constructors apply command defaults separately. CRC verification is explicit, preserving the upstream subscriber's behavior of delivering all samples.

The SDK preserves the previous `cyclonedds` 3.0.2 string conversion behavior, with narrower transport semantics than C++ `std::string`: outgoing conversion rejects embedded NUL bytes, and incoming conversion replaces invalid UTF-8 with the Unicode replacement character. C++ preserves those bytes. Ordinary valid UTF-8 JSON text and binary payloads carried in `Vec<u8>` are unaffected.

## RPC behavior

The send topic is `rt/api/<service>/request`, and the receive topic is `rt/api/<service>/response`. Priority, lease ID, API ID, no-reply flag, text, and binary payloads are preserved. The default timeout is one second. Durations are truncated to microseconds; zero waits indefinitely for a reply, matching C++ `RequestFuture`/`MutexCond`, while cancellation and closure still release pending calls. Discovery waiting follows C++'s half-timeout/capped-one-second rule; reply waiting gets its own timeout after the send.

Version queries use empty parameters, a one-second timeout, and two attempts on send failure or timeout. Noop uses up to ten 20-ms attempts and accepts server status 3203 as success. Lease renewal uses an empty string, applies every 30% of the microsecond term, and resets only for server status 3206. Owner context is supplied explicitly (`hostname/service/pid` is the upstream convention).

Opaque request IDs use process-wide monotonically allocated nanosecond identities with an epoch seed. This prevents concurrent clients from sharing IDs while retaining the protocol's signed 64-bit field. Cancellation and late-response handling are Rust ownership improvements: a dropped call immediately unregisters itself, and unknown/duplicate responses are ignored.

## Async boundaries

CycloneDDS network operations remain native. Creation, reliable writes, and teardown are dispatched to Tokio's blocking pool. Receive listeners only update arrival state and wake Tokio tasks; user callbacks run as async tasks. The crate's cache-drain API is nonblocking. No blocking socket/file/sleep operation runs on a Tokio worker.

`ChannelFactory::new(domain_id)` and `with_qos(domain_id, qos)` read `CYCLONEDDS_URI` without changing it. Alternatively, `ChannelFactory::with_interface(domain_id, network_interface)` synchronously generates domain-specific XML and replaces that variable, then returns a future for asynchronous DDS creation. Call it only during single-threaded startup before creating Tokio, DDS entities, or other threads. Its public signature is not `unsafe`, as requested, but the internal `std::env::set_var` still depends on a caller-enforced process-wide precondition: concurrent environment access, including native code, can cause undefined behavior on Unix. An SDK lock cannot establish safety for external accesses.

The change affects the current process and children inheriting its environment, not the parent shell or persistent system settings. Configuration is replaced, not merged or restored on cancellation, failure, or closure. Keep it unchanged until initialization completes. Existing domains retain their configuration; participants sharing a domain ID reuse it. Use combined startup XML for multiple domain configurations. No native domain API is called directly. If `CYCLONEDDS_URI` is unset, CycloneDDS selects interfaces automatically.

Explicit close before runtime shutdown permits native resources to finish teardown. Detached native writes already running cannot be cancelled by dropping their async future; pending RPC bookkeeping is nevertheless removed immediately.

## Verification limits

Unit tests verify protocol requests, returned errors, data parsing, asynchronous resource behavior, DDS layout, checksums, and local DDS loopback. They do not establish that every firmware accepts every advertised API or verify real actuator behavior. No robot motion is initiated during development verification.

## Direct DDS bindings

The transport now depends directly on `cyclonedds-rust-sys`. The SDK owns entity and listener lifetimes, returns reader loans with RAII, and converts between public Rust messages and separate C-compatible layouts. Native string pointers use `std::ffi::c_char` for both macOS and Linux ARM64. Serialization remains in CycloneDDS; existing XTypes blobs, DDS names, field order, and independent CDR fixtures are retained.

Public message fields, channel methods, RPC, robot clients, and asynchronous behavior are retained. Code that previously imported dependency types must import `unitree_sdk2::dds::{Qos, DdsError, DdsType}` instead. The SDK provides its own QoS policies and error categories. Its unsafe `DdsType` contract describes unkeyed native layouts; custom message implementations must migrate to this contract. It does not re-export the former wrapper's general-purpose discovery, dynamic-type, or serialization APIs.
