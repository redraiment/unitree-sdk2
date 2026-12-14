//! 上游 C++ IDL 头文件的扫描与解析。
//!
//! 以 C++ 成员声明与 `TopicTraits` 中的 XTypes 元数据为权威来源，不猜测布局。

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use super::Result;

/// IDL 中允许出现的标量类型，与 `unitree_sdk2` 的头文件一一对应。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Primitive {
    Bool,
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    F32,
    F64,
}

impl Primitive {
    fn from_cpp(name: &str) -> Option<Self> {
        Some(match name {
            "bool" => Self::Bool,
            "int8_t" => Self::I8,
            "int16_t" => Self::I16,
            "int32_t" => Self::I32,
            "int64_t" => Self::I64,
            "uint8_t" => Self::U8,
            "uint16_t" => Self::U16,
            "uint32_t" => Self::U32,
            "uint64_t" => Self::U64,
            "float" => Self::F32,
            "double" => Self::F64,
            _ => return None,
        })
    }

    /// 对应的 Rust 标量名。
    pub(crate) fn rust(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::F32 => "f32",
            Self::F64 => "f64",
        }
    }

    /// 位宽，供样本生成使用。
    pub(crate) fn bits(self) -> u32 {
        match self {
            Self::Bool => 1,
            Self::I8 | Self::U8 => 8,
            Self::I16 | Self::U16 => 16,
            Self::I32 | Self::U32 | Self::F32 => 32,
            Self::I64 | Self::U64 | Self::F64 => 64,
        }
    }

    pub(crate) fn is_unsigned(self) -> bool {
        matches!(self, Self::U8 | Self::U16 | Self::U32 | Self::U64)
    }

    pub(crate) fn is_signed(self) -> bool {
        matches!(self, Self::I8 | Self::I16 | Self::I32 | Self::I64)
    }

    /// XCDR1 中的字节宽度，同时是写入前的对齐要求。
    pub(crate) fn width(self) -> usize {
        match self {
            Self::Bool | Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
            Self::I64 | Self::U64 | Self::F64 => 8,
        }
    }
}

/// 字段类型：标量、字符串、定长数组、变长序列与嵌套结构体。
#[derive(Clone, Debug)]
pub(crate) enum Type {
    Primitive(Primitive),
    Text,
    Array(Box<Type>, usize),
    Sequence(Box<Type>),
    Struct(String),
}

pub(crate) struct Field {
    pub(crate) name: String,
    pub(crate) ty: Type,
}

pub(crate) struct Message {
    pub(crate) name: String,
    pub(crate) typename: String,
    pub(crate) module: &'static str,
    pub(crate) source: String,
    pub(crate) fields: Vec<Field>,
    pub(crate) info: Vec<u8>,
    pub(crate) map: Vec<u8>,
}

/// 全部消息及其按 DDS 类型名建立的索引，供样本生成与 CDR 编码回溯引用。
pub(crate) struct Catalog {
    pub(crate) messages: Vec<Message>,
    indices: HashMap<String, usize>,
}

impl Catalog {
    pub(crate) fn message(&self, typename: &str) -> Result<&Message> {
        let index = self
            .indices
            .get(typename)
            .ok_or_else(|| format!("未声明的类型：{typename}"))?;
        Ok(&self.messages[*index])
    }
}

pub(crate) fn parse(cpp: &Path) -> Result<Catalog> {
    let mut paths = collect(&cpp.join("include/unitree/idl"))?;
    paths.sort();
    let mut declarations = list(&cpp.join("include/unitree/robot/internal/internal_idl_decl"))?;
    declarations.sort();
    paths.extend(declarations);

    let mut messages = Vec::with_capacity(paths.len());
    for path in &paths {
        let source = fs::read_to_string(path)
            .map_err(|error| format!("无法读取 {}：{error}", path.display()))?;
        let relative = relative_path(cpp, path);
        messages.push(parse_message(&source, &relative)?);
    }

    let mut indices = HashMap::with_capacity(messages.len());
    for (index, message) in messages.iter().enumerate() {
        indices.insert(message.typename.clone(), index);
    }
    Ok(Catalog { messages, indices })
}

fn parse_message(source: &str, relative: &str) -> Result<Message> {
    let (class, body) = class_definition(source)?;
    let typename = type_name(source)?;
    let mut fields = Vec::new();
    for line in body.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        fields.push(parse_field(line)?);
    }
    Ok(Message {
        name: rust_name(class),
        module: module_of(&typename),
        typename,
        source: relative.to_string(),
        info: blob(source, "info")?,
        map: blob(source, "map")?,
        fields,
    })
}

/// 找到带 `private:` / `public:` 分区的类定义，返回类名与成员声明正文。
fn class_definition(source: &str) -> Result<(&str, &str)> {
    let mut offset = 0;
    while let Some(index) = source[offset..].find("class ") {
        let name_start = offset + index + "class ".len();
        let name_length = source[name_start..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(source.len() - name_start);
        if name_length > 0 {
            let rest = &source[name_start + name_length..];
            if let Some(body) = class_body(rest) {
                return Ok((&source[name_start..name_start + name_length], body));
            }
        }
        offset = name_start;
    }
    Err("未找到 class 定义".to_string())
}

fn class_body(rest: &str) -> Option<&str> {
    let brace = rest.find('{')?;
    if !rest[..brace].trim().is_empty() {
        return None;
    }
    let after_brace = &rest[brace + 1..];
    let private = after_brace.find("private:")?;
    if !after_brace[..private].trim().is_empty() {
        return None;
    }
    let body = &after_brace[private + "private:".len()..];
    let public = body.find("public:")?;
    Some(&body[..public])
}

fn type_name(source: &str) -> Result<String> {
    let marker = "::getTypeName()";
    let index = source
        .find(marker)
        .ok_or_else(|| "缺少 TopicTraits::getTypeName".to_string())?;
    let rest = source[index + marker.len()..].trim_start();
    let body = rest
        .strip_prefix('{')
        .ok_or_else(|| "getTypeName 后缺少 {".to_string())?
        .trim_start();
    let tail = body
        .strip_prefix("return \"")
        .ok_or_else(|| "getTypeName 缺少返回字面量".to_string())?;
    let end = tail
        .find('"')
        .ok_or_else(|| "getTypeName 返回字面量未闭合".to_string())?;
    Ok(tail[..end].to_string())
}

/// 读取 `type_{kind}_blob()` 的字节，并核对 `type_{kind}_blob_sz()` 的声明长度。
fn blob(source: &str, kind: &str) -> Result<Vec<u8>> {
    let declared = blob_size(source, kind)?;
    let marker = format!("::type_{kind}_blob()");
    let index = source
        .find(&marker)
        .ok_or_else(|| format!("缺少 {marker}"))?;
    let rest = &source[index + marker.len()..];
    let declaration = "static const uint8_t blob[] = {";
    let start = rest
        .find(declaration)
        .ok_or_else(|| format!("{kind} blob 缺少静态数组声明"))?
        + declaration.len();
    let body = &rest[start..];
    let end = body
        .find("};")
        .ok_or_else(|| format!("{kind} blob 缺少结束括号"))?;
    let bytes = hex_bytes(&body[..end]);
    if bytes.len() != declared {
        return Err(format!(
            "{kind} blob 实际 {} 字节，声明为 {declared} 字节",
            bytes.len()
        ));
    }
    Ok(bytes)
}

fn blob_size(source: &str, kind: &str) -> Result<usize> {
    let marker = format!("::type_{kind}_blob_sz() {{ return ");
    let index = source
        .find(&marker)
        .ok_or_else(|| format!("缺少 {marker}…"))?;
    let rest = &source[index + marker.len()..];
    let end = rest
        .find(';')
        .ok_or_else(|| format!("{kind} blob 大小缺少分号"))?;
    rest[..end]
        .trim()
        .parse()
        .map_err(|error| format!("{kind} blob 大小无法解析：{error}"))
}

fn hex_bytes(body: &str) -> Vec<u8> {
    let bytes = body.as_bytes();
    let mut values = Vec::new();
    let mut index = 0;
    while index + 3 < bytes.len() {
        if bytes[index] == b'0' && bytes[index + 1] == b'x' {
            if let (Some(high), Some(low)) =
                (hex_digit(bytes[index + 2]), hex_digit(bytes[index + 3]))
            {
                values.push(high * 16 + low);
                index += 4;
                continue;
            }
        }
        index += 1;
    }
    values
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn parse_field(line: &str) -> Result<Field> {
    let declaration = line
        .strip_suffix(';')
        .ok_or_else(|| format!("字段声明缺少分号：{line}"))?;
    let initializer = declaration.find('=').unwrap_or(declaration.len());
    let declaration = declaration[..initializer].trim_end();
    let (ty, name) = declaration
        .rsplit_once(char::is_whitespace)
        .ok_or_else(|| format!("无法拆分字段声明：{line}"))?;
    let name = name
        .strip_suffix('_')
        .ok_or_else(|| format!("字段名缺少尾随下划线：{name}"))?;
    Ok(Field {
        name: name.to_string(),
        ty: parse_type(ty)?,
    })
}

fn parse_type(cpp: &str) -> Result<Type> {
    let cpp = cpp.trim();
    if let Some(primitive) = Primitive::from_cpp(cpp) {
        return Ok(Type::Primitive(primitive));
    }
    if cpp == "std::string" {
        return Ok(Type::Text);
    }
    if let Some(rest) = cpp.strip_prefix("std::array<") {
        let rest = rest
            .strip_suffix('>')
            .ok_or_else(|| format!("std::array 缺少右尖括号：{cpp}"))?;
        let (element, count) = rest
            .rsplit_once(',')
            .ok_or_else(|| format!("std::array 缺少长度：{cpp}"))?;
        let count = count
            .trim()
            .parse()
            .map_err(|error| format!("std::array 长度无法解析：{cpp}（{error}）"))?;
        return Ok(Type::Array(Box::new(parse_type(element)?), count));
    }
    if let Some(rest) = cpp.strip_prefix("std::vector<") {
        let rest = rest
            .strip_suffix('>')
            .ok_or_else(|| format!("std::vector 缺少右尖括号：{cpp}"))?;
        return Ok(Type::Sequence(Box::new(parse_type(rest)?)));
    }
    if let Some(rest) = cpp.strip_prefix("::") {
        return Ok(Type::Struct(rest.to_string()));
    }
    Err(format!("不支持的 C++ 类型：{cpp}"))
}

/// 上游若干类型名不符合 Rust 命名习惯，这里做固定映射。
pub(crate) fn rust_name(name: &str) -> String {
    match name {
        "IMUState_" => "ImuState".to_string(),
        "doubleIMUState_" => "DoubleImuState".to_string(),
        "Pose2D_" => "Pose2d".to_string(),
        "String_" => "StringMsg".to_string(),
        _ => name.strip_suffix('_').unwrap_or(name).to_string(),
    }
}

pub(crate) fn field_name(name: &str) -> String {
    match name {
        "fn" | "type" | "self" | "mod" | "use" => format!("r#{name}"),
        _ => name.to_string(),
    }
}

/// DDS 类型名的命名空间决定所属 Rust 模块，未知命名空间归入 `ros2`。
pub(crate) fn module_of(typename: &str) -> &'static str {
    match typename.split("::").next().unwrap_or_default() {
        "unitree_api" => "api",
        "unitree_go" => "go2",
        "unitree_hg" => "hg",
        "unitree_hg_doubleimu" => "hg_doubleimu",
        _ => "ros2",
    }
}

fn collect(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    walk(directory, &mut files)?;
    Ok(files)
}

fn walk(directory: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("无法读取目录 {}：{error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("无法读取目录项：{error}"))?;
        let path = entry.path();
        if path.is_dir() {
            walk(&path, files)?;
        } else if is_header(&path) {
            files.push(path);
        }
    }
    Ok(())
}

fn list(directory: &Path) -> Result<Vec<PathBuf>> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("无法读取目录 {}：{error}", directory.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("无法读取目录项：{error}"))?;
        let path = entry.path();
        if path.is_file() && is_header(&path) {
            files.push(path);
        }
    }
    Ok(files)
}

fn is_header(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "hpp")
}

/// 生成物中记录的头文件路径统一使用正斜杠，与 C++ 侧书写习惯一致。
fn relative_path(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
