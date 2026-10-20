#!/bin/sh
# Run from the crate root. Configure localhost before starting any DDS process.
set -eu
CYCLONEDDS_URI="$(cat config/cyclonedds-loopback.xml)"
export CYCLONEDDS_URI
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --no-default-features
for device in go2 go2w b2 b2w g1 g1d h1 h2 r1 a2 as2; do
    cargo check --no-default-features --features "$device" --all-targets
done
