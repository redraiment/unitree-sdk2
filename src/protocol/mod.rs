//! 宇树 SDK2 通信协议与线格式定义。
//!
//! - [`idl`]：与上游 C++ 线格式及 XTypes 元数据兼容的 DDS 消息定义与底层包 CRC 校验；
//! - [`rpc`]：构建在异步发布/订阅主题之上的请求/响应与租约协议；
//! - [`remote`]：宇树 40 字节无线遥控器线格式帧编解码与滤波。

pub mod idl;
pub mod remote;
pub mod rpc;
