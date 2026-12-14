//! 由解析结果生成 Rust 绑定、XTypes 元数据文件与 XCDR1 夹具。

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use super::Result;
use super::cdr;
use super::idl::Catalog;
use super::idl::Message;
use super::idl::Type;
use super::idl::field_name;
use super::idl::module_of;
use super::idl::rust_name;

pub(crate) fn emit(output: &Path, catalog: &Catalog) -> Result<()> {
    let mut groups: Vec<(&str, Vec<&Message>)> = Vec::new();
    for message in &catalog.messages {
        match groups
            .iter_mut()
            .find(|(module, _)| *module == message.module)
        {
            Some((_, items)) => items.push(message),
            None => groups.push((message.module, vec![message])),
        }
    }

    let mut paths = Vec::with_capacity(groups.len());
    for (module, items) in groups {
        generate_module(output, module, &items, catalog)?;
        paths.push(output.join(format!("{module}.rs")));
    }
    format(&paths)?;

    println!(
        "Generated {} messages in {} modules with C++ XTypes metadata and independent XCDR1 fixtures.",
        catalog.messages.len(),
        paths.len()
    );
    Ok(())
}

fn generate_module(
    output: &Path,
    module: &str,
    items: &[&Message],
    catalog: &Catalog,
) -> Result<()> {
    let metadata = output.join("metadata").join(module);
    let fixtures = output.join("fixtures").join(module);
    create_directory(&metadata)?;
    create_directory(&fixtures)?;

    let mut lines = vec![
        "//! 与上游 C++ IDL 一致的 DDS 消息声明。".to_string(),
        "//! 使用 `cargo xtask generate-idl` 重新生成（默认读取 providers/unitree_sdk2）。"
            .to_string(),
        String::new(),
    ];

    for message in items {
        let prefix = snake(&message.name).to_ascii_uppercase();
        for (kind, blob) in [("info", &message.info), ("map", &message.map)] {
            let file = format!("{}.{kind}.bin", message.name);
            let relative = format!("metadata/{module}/{file}");
            write_file(&metadata.join(&file), blob)?;
            lines.push(format!(
                "const {prefix}_{}: &[u8] = include_bytes!(\"{relative}\");",
                kind.to_ascii_uppercase()
            ));
        }
        lines.push(String::new());

        lines.push(format!(
            "/// `{}`，来源：`{}`。",
            message.typename, message.source
        ));
        let manual_default = message
            .fields
            .iter()
            .any(|field| matches!(&field.ty, Type::Array(_, count) if *count > 32));
        lines.push(if manual_default {
            "#[derive(Clone, Debug, PartialEq)]".to_string()
        } else {
            "#[derive(Clone, Debug, PartialEq, Default)]".to_string()
        });
        lines.push(format!("pub struct {} {{", message.name));
        for field in &message.fields {
            lines.push(format!(
                "    pub {}: {},",
                field_name(&field.name),
                rust_type(&field.ty)
            ));
        }
        lines.push("}".to_string());
        lines.push(String::new());

        if manual_default {
            lines.push(format!("impl Default for {} {{", message.name));
            lines.push("    fn default() -> Self {".to_string());
            lines.push("        Self {".to_string());
            for field in &message.fields {
                lines.push(format!(
                    "            {}: {},",
                    field_name(&field.name),
                    default_expr(&field.ty)
                ));
            }
            lines.push("        }".to_string());
            lines.push("    }".to_string());
            lines.push("}".to_string());
            lines.push(String::new());
        }

        lines.push("crate::impl_dds_type!(".to_string());
        lines.push(format!(
            "    {}, Native{}, \"{}\", {prefix}_INFO, {prefix}_MAP, {{",
            message.name, message.name, message.typename
        ));
        for field in &message.fields {
            lines.push(format!(
                "        {}: {},",
                field_name(&field.name),
                rust_type(&field.ty)
            ));
        }
        lines.push("    }".to_string());
        lines.push(");".to_string());
        lines.push(String::new());
    }

    lines.push("#[cfg(test)]".to_string());
    lines.push("mod tests {".to_string());
    for message in items {
        lines.push(format!("    use super::{};", message.name));
    }
    lines.push("    use crate::testing::idl::Sample;".to_string());
    lines.push("    use crate::testing::idl::check;".to_string());
    lines.push(String::new());

    for message in items {
        lines.push(format!("    impl Sample for {} {{", message.name));
        lines.push("        fn sample(seed: &mut u64) -> Self {".to_string());
        lines.push("            Self {".to_string());
        for field in &message.fields {
            lines.push(format!(
                "                {}: Sample::sample(seed),",
                field_name(&field.name)
            ));
        }
        lines.push("            }".to_string());
        lines.push("        }".to_string());
        lines.push("    }".to_string());
        lines.push(String::new());

        lines.push("    #[test]".to_string());
        lines.push(format!(
            "    fn {}_cpp_wire_contract() {{",
            snake(&message.name)
        ));
        lines.push(format!(
            "        check::<{}>(\"{}\", include_bytes!(\"fixtures/{module}/{}.cdr\"));",
            message.name, message.typename, message.name
        ));
        lines.push("    }".to_string());
        lines.push(String::new());

        let bytes = cdr::fixture(catalog, &message.typename)?;
        write_file(&fixtures.join(format!("{}.cdr", message.name)), &bytes)?;
    }

    lines.push("    #[tokio::test]".to_string());
    lines.push("    async fn cpp_metadata_creates_native_topics() {".to_string());
    lines.push(format!(
        "        let factory = crate::testing::transport::factory({}, crate::transport::ChannelQos::default()).await;",
        test_domain(module)
    ));
    for message in items {
        lines.push(format!(
            "        crate::testing::idl::native_roundtrip::<{}>(&factory, \"sdk2_schema_{module}_{}\").await;",
            message.name, message.name
        ));
    }
    lines.push("        factory.close().await.unwrap();".to_string());
    lines.push("    }".to_string());
    lines.push("}".to_string());
    lines.push(String::new());

    write_file(
        &output.join(format!("{module}.rs")),
        lines.join("\n").as_bytes(),
    )
}

/// 每个模块使用独立的 DDS 域，避免测试相互串流。
fn test_domain(module: &str) -> u16 {
    match module {
        "api" => 221,
        "go2" => 222,
        "hg" => 223,
        "hg_doubleimu" => 224,
        _ => 225,
    }
}

fn rust_type(ty: &Type) -> String {
    match ty {
        Type::Primitive(primitive) => primitive.rust().to_string(),
        Type::Text => "String".to_string(),
        Type::Array(inner, count) => format!("[{}; {count}]", rust_type(inner)),
        Type::Sequence(inner) => format!("Vec<{}>", rust_type(inner)),
        Type::Struct(typename) => {
            let last = typename.rsplit("::").next().unwrap_or(typename);
            format!(
                "crate::protocol::idl::{}::{}",
                module_of(typename),
                rust_name(last)
            )
        }
    }
}

fn default_expr(ty: &Type) -> &'static str {
    match ty {
        Type::Array(..) => "std::array::from_fn(|_| Default::default())",
        _ => "Default::default()",
    }
}

/// 把类名转成 snake_case：先拆连续大写缩写，再拆大小写交界。
fn snake(name: &str) -> String {
    let mut first = String::with_capacity(name.len() + 4);
    let bytes = name.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if !bytes[index].is_ascii_uppercase() {
            first.push(bytes[index] as char);
            index += 1;
            continue;
        }
        let start = index;
        let mut end = index;
        while end < bytes.len() && bytes[end].is_ascii_uppercase() {
            end += 1;
        }
        let run = &name[start..end];
        if run.len() >= 2 && end < bytes.len() && bytes[end].is_ascii_lowercase() {
            first.push_str(&run[..run.len() - 1]);
            first.push('_');
            first.push_str(&run[run.len() - 1..]);
        } else {
            first.push_str(run);
        }
        index = end;
    }

    let mut second = String::with_capacity(first.len() + 4);
    let bytes = first.as_bytes();
    for index in 0..bytes.len() {
        second.push(bytes[index] as char);
        if (bytes[index].is_ascii_lowercase() || bytes[index].is_ascii_digit())
            && bytes
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_uppercase())
        {
            second.push('_');
        }
    }
    second.to_ascii_lowercase()
}

fn create_directory(directory: &Path) -> Result<()> {
    fs::create_dir_all(directory)
        .map_err(|error| format!("无法创建目录 {}：{error}", directory.display()))
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes).map_err(|error| format!("无法写入 {}：{error}", path.display()))
}

/// 用 rustfmt 统一生成物格式；`rustfmt` 缺失时保留未格式化输出并给出提示。
fn format(paths: &[PathBuf]) -> Result<()> {
    let status = Command::new("rustfmt")
        .arg("--edition")
        .arg("2024")
        .args(paths)
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("rustfmt 失败：{status}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("未找到 rustfmt，生成物保持未格式化");
            Ok(())
        }
        Err(error) => Err(format!("无法启动 rustfmt：{error}")),
    }
}
