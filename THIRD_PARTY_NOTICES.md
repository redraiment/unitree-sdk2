# Upstream notices

The message schemas, metadata, protocol constants, and translated SDK behavior in this project derive from Unitree Robotics' C++ `unitree_sdk2` and Python `unitree_sdk2_python` repositories. Their original BSD 3-Clause notices are retained in:

- `licenses/unitree-sdk2-cpp.txt`
- `licenses/unitree-sdk2-python.txt`

The convenience DDS wrappers also carry the upstream notice: Copyright (c) 2025, Unitree Robotics Co., Ltd. All rights reserved.

Rust dependencies retain their respective package licenses. Native DDS transport is supplied through the `cyclonedds-rust-sys` dependency; the Unitree precompiled C++ libraries and Python shared libraries are not linked or shipped by this crate.
