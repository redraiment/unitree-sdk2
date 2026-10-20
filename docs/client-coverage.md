# High-level client coverage

The implementation uses the C++ SDK as the protocol authority. Headers with inline implementations were inspected directly. For declaration-only clients, `objdump -dr -C lib/x86_64/libunitree_sdk2.a` supplied call overloads, payload types, API registration, and local return codes; the Python implementation was used as a secondary reference. No C++ library is linked into the Rust library.

| Device | Client | C++ methods¹ | Rust methods² | Evidence |
|---|---|---:|---:|---|
| a2 | audio | 6 | 6 | C++ inline |
| a2 | sport | 22 | 22 | C++ inline |
| as2 | audio | 6 | 6 | C++ inline |
| as2 | sport | 32 | 32 | C++ inline |
| b2 | back_video | 1 | 1 | C++ header + x86_64 archive |
| b2 | config | 5 | 5 | C++ header + x86_64 archive |
| b2 | front_video | 1 | 1 | C++ header + x86_64 archive |
| b2 | motion_switcher | 5 | 5 | C++ header + x86_64 archive |
| b2 | robot_state | 6 | 6 | C++ header + x86_64 archive |
| b2 | sport | 23 | 24 | C++ header + x86_64 archive |
| g1 | agv | 2 | 2 | C++ inline |
| g1 | arm | 4 | 4 | C++ inline |
| g1 | audio | 6 | 6 | C++ inline |
| g1 | loco | 33 | 36 | C++ inline |
| go2 | config | 5 | 5 | C++ header + x86_64 archive |
| go2 | obstacles_avoid | 6 | 6 | C++ header + x86_64 archive |
| go2 | robot_state | 3 | 3 | C++ header + x86_64 archive |
| go2 | sport | 39 | 41 | C++ header + x86_64 archive |
| go2 | utrack | 3 | 3 | C++ header + x86_64 archive |
| go2 | video | 1 | 1 | C++ header + x86_64 archive |
| go2 | vui | 6 | 6 | C++ header + x86_64 archive |
| h1 | loco | 32 | 32 | C++ inline |
| h2 | arm | 4 | 4 | C++ inline |
| h2 | loco | 35 | 35 | C++ inline |
| r1 | audio | 6 | 6 | C++ inline |
| r1 | loco | 13 | 13 | C++ inline |
| b2 | vui | — | 6 | Python-only client |

¹ Excludes constructors/destructors and `Init`, includes C++ overloads. `SubscribeChangeStatus` is counted separately below because it returns `void`.
² Excludes constructors, connection helpers, transport accessors, and subscription methods. Rust renames overloaded methods and exposes typed return values instead of output references. G1 includes three Python-only transition helpers; Go2 keeps both auto-recovery spellings. `move` is written `r#move` because it is a Rust keyword.

Cross-device `robots::motion_switcher` is always available, and `b2::motion_switcher` re-exports it. `go2w`, `b2w`, and `g1d` feature/module aliases reuse the corresponding upstream device service contracts.

## Deliberate C++ precedence

| Operation | C++ behavior implemented | Python difference |
|---|---|---|
| Most no-argument methods | Empty parameter string | Serializes `{}` |
| Go2 `Euler` | No reply | Waits for reply |
| Go2 `FreeWalk` | `{"data":true}` | `{}` |
| B2 `Move` | Waits for reply | No reply |
| B2 `MoveToPos` | Keys `x`, `y`, `z`; yaw in `z` | Uses `yaw` |
| B2 continuous gait / handstand / auto recovery | Boolean payload | Python annotations accept integers |
| B2 trajectory with length other than 30 | Returns SDK error `-3`, verified in archive | Returns `4101` |
| Go2 obstacle avoidance movement | Waits for reply for velocity, incremental position, and absolute position | No reply |
| G1 preset arm action | `{"action_id":id}` | `{"data":id}` |
| G1 `right kiss` preset | ID `12` | ID `13` |
| G1 custom arm action name | Raw string interpolation, as in C++ | No corresponding method |
| G1 `SwitchToUserCtrl` | `{"data":false}`, C++ default-initialized boolean | Same behavior in current Python |
| Audio stream | Parameter plus binary, no reply | Waits for reply via request-with-parameter-and-binary helper |
| Audio stop | Awaits the attempt and discards its status | Same behavior in current Python |
| Audio TTS | Wrapping `u32` counter cast to `i32`; speaker ID cast to `u16` | Python integers are unbounded |
| Audio volume | C++ cast from `i32` response to `u8` | Python returns an untyped JSON object |
| H2 available FSM IDs | Zip IDs/names, truncate to shorter list | Return parallel lists |

Suspected upstream defects are intentionally not corrected. In particular, the G1 right-kiss alias and unescaped custom-action name are preserved pending user approval for a behavior change. JSON object key ordering and insignificant whitespace are not treated as protocol differences.

## C++ response parsing

The response decoders preserve the source JSON conversion rules as well as ordinary, correctly typed responses:

- Integer fields use `AnyNumberCast` semantics: numeric floating-point values truncate toward zero; integral values narrow to the destination width. Boolean and string tokens are rejected for integer fields. Boolean fields accept both boolean tokens and numeric values, with zero meaning false. Floating-point values outside the integer destination range are rejected because C++ does not define that conversion.
- Go2/B2 `ServiceSwitch` validates the response's required string `name` before interpreting numeric `status`; it does not compare the returned name with the requested name. Only status `5` becomes local error `5202`; other statuses except `0`/`1` become `5201`.
- B2 `LowPowerSwitch` ignores its successful response body and propagates RPC status unchanged. `LowPowerStatus` returns the decoded integer status without inventing a local `5204` mapping. The declared `5203`/`5204` constants remain available.
- Go2/B2 `meta_json` serializes the decoded metadata structure, retaining only `name`, `lastModified`, `size`, and `epoch`. Unknown fields at either JSON level are ignored.
- Direct C++ vector/map decoders accept null or an empty response string as an empty collection. Nested collection fields also accept null or omission. A Jsonize response object itself is required: null, scalar, or array roots are rejected. These distinctions apply to service lists, package module versions, humanoid phases, H2 available FSM IDs, and A2/AS2 state maps.
- H1's seven query methods and A2/AS2 `GetState` parse before returning RPC status. A malformed response therefore produces a JSON error even when RPC status is nonzero. H1 also attempts to decode an empty response after a transport failure, yielding a JSON error. A2/AS2 decode that empty response as an empty map and then propagate the transport error. `ClientTransport::call_with_status` retains status and payload so this ordering is preserved.

Evidence includes `common/any.hpp::AnyNumberCast`, the corresponding Jsonize type headers, and relocations in the x86_64 archive. `FromAny(int32_t&)` calls `AnyNumberCast<int32_t>` at object offset `0x400`; `FromAny(int64_t&)` calls its 64-bit specialization at `0x452`; `FromAny(bool&)` calls its boolean specialization at `0x504`. `ClientBase::Call` copies response data at `0x3b5` before reading status at `0x3d9`. Empty input is handled by `FromJsonString` at `0x177e`–`0x1791`, while `FromAny(Jsonize&)` requires a map at `0x999`.

## Configuration subscriptions

Go2 and B2 both use `unitree_go::msg::dds_::ConfigChangeStatus_` on `rt/config_change_status`. `subscribe_change_status` returns an owned `ConfigSubscription`, whose asynchronous `recv` yields updates for the requested name and skips other names. A caller can own several subscriptions; dropping one releases its reader. This replaces the C++ callback API with an asynchronous Rust stream-style interface.

## Validation boundaries

Every typed public behavior method is exercised from an inline `mod tests` using an asynchronous recording transport. Tests verify request API IDs, integer/boolean distinctions, JSON field names, empty parameters, no-reply policies, binary preservation, typed response decoding, local state transitions, and source-specific error handling. DDS channel serialization and loopback RPC are tested in their respective modules. These tests do not substitute for hardware acceptance tests of robot-side motion or service availability.

No RPC server implementation or upstream test program was migrated.
