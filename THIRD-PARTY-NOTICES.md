# 第三方声明

本 crate 的消息定义、XTypes 元数据、协议常量与部分 SDK 行为，来自宇树科技（Unitree Robotics）的官方 SDK 仓库。本文件收录这些来源的完整版权声明与许可条款，并随 crate 一起分发。

本项目自身代码采用 GNU Affero General Public License 第 3 版或更新版本（`AGPL-3.0-or-later`），见根目录 `LICENSE`。本文件收录的第三方材料仍适用各自的 BSD 3-Clause 条款，不因本项目采用 AGPL 而改变；BSD 3-Clause 与 AGPL 兼容，可按本文件保留声明后并入本项目分发。

## 来源与派生范围

| 来源仓库 | 对应版本 | 被使用的部分 |
| --- | --- | --- |
| `unitree_sdk2`（C++，权威基准） | `b7fec6020eb93d4c059a6edf19905e12a75a8d3d` | DDS 消息字段布局与 XTypes 元数据、RPC API 编号与协议常量、CRC 算法与内存布局、底层控制指令语义、无线遥控器协议 |
| `unitree_sdk2_python`（Python，辅助参考） | `814556d15970dd2ecf1c9984e845ca02ab07e206` | 仅上游 Python 提供的客户端行为（如 B2 VUI）、JSON 转换与响应解析规则 |
| `unitree_sdk2` 中的 `include/unitree/dds_wrapper` 子树 | 同 C++ 仓库 | 遥控器按键边沿检测与摇杆轴平滑的算法行为 |

生成文件的来源记录在对应的 Rust 文档注释中：`src/protocol/idl/api.rs`、`go2.rs`、`hg.rs`、`hg_doubleimu.rs`、`ros2.rs` 的每个消息类型都标注了上游头文件路径；`metadata/*.bin` 与 `fixtures/*.cdr` 由 `cargo xtask generate-idl` 从这些头文件导出。

## unitree_sdk2（C++）

```
BSD 3-Clause License

Copyright (c) 2016-2023 HangZhou YuShu TECHNOLOGY CO.,LTD. ("Unitree Robotics")
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## unitree_sdk2_python

```
BSD 3-Clause License

Copyright (c) 2016-2024 HangZhou YuShu TECHNOLOGY CO.,LTD. ("Unitree Robotics")
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

* Neither the name of the copyright holder nor the names of its
  contributors may be used to endorse or promote products derived from
  this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## dds_wrapper 子树的保留声明

`include/unitree/dds_wrapper` 下的源文件带有以下声明，该子树未附带独立的许可文本，适用同一 BSD 3-Clause 条款：

```
Copyright (c) 2025, Unitree Robotics Co., Ltd.
All rights reserved.
```

## Rust 依赖

Rust 依赖保留各自软件包的许可证，可通过 `cargo tree` 与各依赖仓库查阅。原生 DDS 传输由 `cyclonedds-rust-sys` 提供；本 crate 不链接或附带宇树预编译的 C++ 库和 Python 共享库。本文件不复制第三方 Rust 依赖的许可文本，发布二进制产品时应由打包流程一并收集依赖许可证。
