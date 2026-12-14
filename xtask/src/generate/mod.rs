//! `generate-idl` 任务：扫描上游 C++ 头文件，重写 `src/protocol/idl/generated/`。
//!
//! 输入是 `providers/unitree_sdk2` 子模块（可用 `--cpp <path>` 覆盖），输出包含消息结构体、
//! XTypes 元数据块、`type_info`/`type_map` 二进制与独立的 XCDR1 夹具。

use std::path::Path;
use std::path::PathBuf;

mod bindings;
mod cdr;
mod cpp;
mod idl;

pub(crate) type Error = String;
pub(crate) type Result<T> = std::result::Result<T, Error>;

/// 生成物在仓库中的固定位置，`crc.rs` 的 `include_bytes!` 依赖这些相对路径。
const OUTPUT_DIRECTORY: &str = "src/protocol/idl/generated";

pub(crate) fn run(root: &Path, arguments: &[String]) -> Result<()> {
    let mut cpp = None;
    let mut cpp_crc = false;
    let mut index = 0;
    while index < arguments.len() {
        match arguments[index].as_str() {
            "--cpp" => {
                index += 1;
                let path = arguments
                    .get(index)
                    .ok_or_else(|| "--cpp 缺少路径参数".to_string())?;
                cpp = Some(PathBuf::from(path));
            }
            "--cpp-crc" => cpp_crc = true,
            _ => return Err(format!("未知参数：{}", arguments[index])),
        }
        index += 1;
    }

    let cpp = cpp.unwrap_or_else(|| root.join("providers/unitree_sdk2"));
    if !cpp.join("include/unitree/idl").is_dir() {
        return Err(format!(
            "{} 缺少 include/unitree/idl；先运行 git submodule update --init --recursive",
            cpp.display()
        ));
    }

    let catalog = idl::parse(&cpp)?;
    let output = root.join(OUTPUT_DIRECTORY);
    bindings::emit(&output, &catalog)?;
    if cpp_crc {
        cpp::regenerate(root, &cpp, &catalog)?;
    }
    Ok(())
}
