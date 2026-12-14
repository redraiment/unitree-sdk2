//! `--cpp-crc`：编译上游 C++ 类，导出 `.memory` 夹具用于验证布局与 CRC。
//!
//! 这里刻意保留 C++ 编译：只有上游编译器产出的内存布局才是 CRC 计算的权威判据，
//! 用 Rust 复刻布局会失去交叉验证的意义。

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

use super::Result;
use super::cdr;
use super::idl::Catalog;
use super::idl::Primitive;
use super::idl::Type;

/// C++ 程序头，路径由编译参数注入，不在这里展开。
const PRELUDE: &str = "#include <cstdio>
    #include <cstring>
    #include <type_traits>
    #include <unitree/idl/go2/LowCmd_.hpp>
    #include <unitree/idl/go2/LowState_.hpp>
    #include <unitree/idl/hg/LowCmd_.hpp>
    #include <unitree/idl/hg/LowState_.hpp>
    #include <unitree/dds_wrapper/common/crc.h>
    int main() {
";

pub(crate) fn regenerate(root: &Path, cpp: &Path, catalog: &Catalog) -> Result<()> {
    let mut source = String::from(PRELUDE);
    for (module, namespace) in [("go2", "unitree_go"), ("hg", "unitree_hg")] {
        for name in ["LowCmd", "LowState"] {
            let typename = format!("{namespace}::msg::dds_::{name}_");
            let ty = Type::Struct(typename.clone());
            let mut seed = 0;
            let value = cdr::sample(catalog, &ty, &mut seed)?;
            let path = root
                .join("src/protocol/idl/generated/fixtures")
                .join(module)
                .join(format!("{name}.memory"));

            source.push_str(&format!(
                "{{\n{typename} value;\nstatic_assert(std::is_trivially_copyable<decltype(value)>::value);\nstd::memset(&value, 0, sizeof(value));\n"
            ));
            source.push_str(&assign(catalog, &ty, &value, "value")?);
            source.push_str(&format!(
                "FILE *out = std::fopen(\"{}\", \"wb\");\nstd::fwrite(&value, sizeof(value), 1, out);\nstd::fclose(out);\n",
                path.display()
            ));
            source.push_str(&format!(
                "std::printf(\"{module}/{name} %zu %08x\\n\",sizeof(value),crc32_core(reinterpret_cast<uint32_t*>(&value), sizeof(value)/4-1));\n}}\n"
            ));
        }
    }
    source.push_str("}\n");

    let directory = env::temp_dir().join(format!("unitree-cpp-crc-{}", std::process::id()));
    let result = compile_and_run(cpp, &directory, &source);
    let _ = fs::remove_dir_all(&directory);
    result
}

fn compile_and_run(cpp: &Path, directory: &Path, source: &str) -> Result<()> {
    fs::create_dir_all(directory)
        .map_err(|error| format!("无法创建临时目录 {}：{error}", directory.display()))?;
    let source_path = directory.join("cpp_vectors.cpp");
    fs::write(&source_path, source)
        .map_err(|error| format!("无法写入 {}：{error}", source_path.display()))?;

    let compiler = env::var("CXX").unwrap_or_else(|_| "clang++".to_string());
    let executable = directory.join("cpp_vectors");
    let status = Command::new(&compiler)
        .arg("-std=c++17")
        .arg(format!("-I{}", cpp.join("include").display()))
        .arg(format!("-I{}", cpp.join("thirdparty/include").display()))
        .arg(format!(
            "-I{}",
            cpp.join("thirdparty/include/ddscxx").display()
        ))
        .arg(&source_path)
        .arg("-o")
        .arg(&executable)
        .status()
        .map_err(|error| format!("无法启动 {compiler}：{error}"))?;
    if !status.success() {
        return Err(format!("编译上游头文件失败：{status}"));
    }

    let status = Command::new(&executable)
        .status()
        .map_err(|error| format!("无法运行 {}：{error}", executable.display()))?;
    if !status.success() {
        return Err(format!("运行 CRC 采样程序失败：{status}"));
    }
    Ok(())
}

fn assign(catalog: &Catalog, ty: &Type, value: &cdr::Value, expression: &str) -> Result<String> {
    match (ty, value) {
        (Type::Struct(typename), cdr::Value::List(values)) => {
            let message = catalog.message(typename)?;
            let mut text = String::new();
            for (field, value) in message.fields.iter().zip(values) {
                text.push_str(&assign(
                    catalog,
                    &field.ty,
                    value,
                    &format!("{expression}.{}()", field.name),
                )?);
            }
            Ok(text)
        }
        (Type::Array(inner, _), cdr::Value::List(values)) => {
            let mut text = String::new();
            for (index, value) in values.iter().enumerate() {
                text.push_str(&assign(
                    catalog,
                    inner,
                    value,
                    &format!("{expression}[{index}]"),
                )?);
            }
            Ok(text)
        }
        (Type::Primitive(primitive), value) => Ok(format!(
            "    {expression} = {};\n",
            literal(*primitive, value)?
        )),
        _ => Err(format!("C++ 初始化不支持该字段类型：{expression}")),
    }
}

fn literal(primitive: Primitive, value: &cdr::Value) -> Result<String> {
    match (primitive, value) {
        (Primitive::Bool, cdr::Value::Bool(flag)) => Ok(flag.to_string()),
        (Primitive::F32, cdr::Value::F32(number)) => Ok(format!("{}f", float_text(*number))),
        (Primitive::F64, cdr::Value::F64(number)) => Ok(float_text(*number)),
        (_, cdr::Value::Unsigned(number)) if primitive.is_unsigned() => Ok(format!("{number}ULL")),
        (_, cdr::Value::Signed(number)) if primitive.is_signed() => Ok(format!("({number}LL)")),
        _ => Err("样本值类型与字段类型不一致".to_string()),
    }
}

/// C++ 浮点字面量必须带小数点或指数，整数值补 `.0`。
fn float_text(value: f64) -> String {
    let mut text = value.to_string();
    if !text.contains('.') && !text.contains('e') && !text.contains('E') {
        text.push_str(".0");
    }
    text
}
