#!/bin/sh
# 转发到 `cargo xtask check`，可从仓库任意位置调用。
set -eu
cd "$(dirname "$0")/.."
exec cargo xtask check
