# 上游版权与许可声明

本项目的消息定义、元数据、协议常量，以及翻译移植的 SDK 行为，来源于宇树机器人的 C++ `unitree_sdk2` 和 Python `unitree_sdk2_python` 仓库。两者原始的 BSD 3-Clause 声明保存在：

- `licenses/unitree-sdk2-cpp.txt`
- `licenses/unitree-sdk2-python.txt`

DDS 便捷封装还保留以下上游声明：Copyright (c) 2025, Unitree Robotics Co., Ltd. All rights reserved.

Rust 依赖保留各自软件包的许可证。原生 DDS 传输由 `cyclonedds-rust-sys` 依赖提供；本 crate 不链接或附带宇树预编译的 C++ 库和 Python 共享库。
