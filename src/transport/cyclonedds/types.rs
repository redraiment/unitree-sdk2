//! 本 SDK 无键 DDS 消息的原生布局与类型描述符。
//!
//! Rust 值不会直接跨越 FFI 边界。生成的 C 布局值在一次原生写入期间，
//! 从写入内存区借用字符串和序列。

use super::TransportError;
use super::TransportResult;
use cyclonedds_rust_sys as sys;
use std::any::Any;
use std::ffi::CStr;
use std::ffi::CString;
use std::ffi::c_char;
use std::mem;
use std::ptr;
use std::slice;

/// 具有 CycloneDDS C 表示及无键描述符的消息。
///
/// # Safety
///
/// 安全性要求：
/// `Native` 必须兼容 C 布局，允许全零初始化，且不含 Rust 拥有的字段或析构函数。
/// `ops` 必须准确描述该布局，包括所有嵌套字段。
/// 转换必须在写入内存区的整个生命周期内保持每个指针有效，
/// 并在接收时克隆所有借用的原生数据。
pub unsafe trait DdsType: Sized + Send + 'static {
    type Native: Sized + 'static;
    fn type_name() -> &'static str;
    fn ops() -> Vec<u32>;
    fn type_metadata_blobs() -> Option<(&'static [u8], &'static [u8])> {
        None
    }
    fn to_native(&self, arena: &mut WriteArena) -> TransportResult<Self::Native>;
    /// # Safety
    ///
    /// 安全性要求：
    /// 在本次调用期间，所有原生指针必须指向有效且正确对齐的 DDS 数据。
    /// 返回值不得借用这些数据。
    unsafe fn from_native(native: &Self::Native) -> TransportResult<Self>;
}

/// 持有单个原生样本引用的临时分配。
#[derive(Default)]
pub struct WriteArena {
    values: Vec<Box<dyn Any>>,
}

impl WriteArena {
    pub fn new() -> Self {
        Self::default()
    }

    fn string(&mut self, value: &str) -> TransportResult<*mut c_char> {
        let value = CString::new(value).map_err(|_| {
            TransportError::BadParameter("DDS strings cannot contain interior NUL bytes".into())
        })?;
        let pointer = value.as_ptr().cast_mut();
        self.values.push(Box::new(value));
        Ok(pointer)
    }

    fn sequence<T: 'static>(&mut self, mut values: Vec<T>) -> TransportResult<NativeSequence<T>> {
        let length = u32::try_from(values.len()).map_err(|_| {
            TransportError::BadParameter("DDS sequence exceeds the u32 length limit".into())
        })?;
        let pointer = if values.is_empty() {
            ptr::null_mut()
        } else {
            values.as_mut_ptr()
        };
        self.values.push(Box::new(values));
        Ok(NativeSequence {
            maximum: length,
            length,
            buffer: pointer,
            release: false,
        })
    }
}

/// CycloneDDS 的 C 序列头；其缓冲区由 DDS 或写入内存区持有。
#[doc(hidden)]
#[repr(C)]
pub struct NativeSequence<T> {
    pub maximum: u32,
    pub length: u32,
    pub buffer: *mut T,
    pub release: bool,
}

#[doc(hidden)]
pub enum FieldKind {
    Scalar(u32),
    Composite(Vec<u32>),
}

/// 生成的消息声明使用的字段转换。
///
/// # Safety
///
/// 安全性要求：
/// 原生布局、字段种类及转换遵守 `DdsType` 的契约。
#[doc(hidden)]
pub unsafe trait DdsField: Sized {
    type Native: 'static;
    fn kind() -> FieldKind;
    fn to_field(&self, arena: &mut WriteArena) -> TransportResult<Self::Native>;
    /// # Safety
    ///
    /// 安全性要求：
    /// 该值及其指向的全部分配必须是有效的 DDS 原生数据。
    unsafe fn from_field(native: &Self::Native) -> TransportResult<Self>;
}

macro_rules! scalar_fields {
    ($($ty:ty => $code:expr),* $(,)?) => {$(
        unsafe impl DdsField for $ty {
            type Native = Self;
            fn kind() -> FieldKind { FieldKind::Scalar($code) }
            fn to_field(&self, _: &mut WriteArena) -> TransportResult<Self> { Ok(*self) }
            unsafe fn from_field(native: &Self) -> TransportResult<Self> { Ok(*native) }
        }
    )*};
}

scalar_fields! {
    u8 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_1BY,
    i8 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_1BY | sys::DDS_OP_FLAG_SGN,
    u16 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_2BY,
    i16 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_2BY | sys::DDS_OP_FLAG_SGN,
    u32 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_4BY,
    i32 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_4BY | sys::DDS_OP_FLAG_SGN,
    u64 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_8BY,
    i64 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_8BY | sys::DDS_OP_FLAG_SGN,
    f32 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_4BY | sys::DDS_OP_FLAG_FP,
    f64 => sys::dds_stream_typecode_primary_DDS_OP_TYPE_8BY | sys::DDS_OP_FLAG_FP,
}

// 使用字节存储，确保即使收到格式错误的布尔值，
// 也不会在转换检查前构造出无效的 Rust `bool`。
unsafe impl DdsField for bool {
    type Native = u8;
    fn kind() -> FieldKind {
        FieldKind::Scalar(sys::dds_stream_typecode_primary_DDS_OP_TYPE_1BY)
    }
    fn to_field(&self, _: &mut WriteArena) -> TransportResult<u8> {
        Ok(u8::from(*self))
    }
    unsafe fn from_field(native: &u8) -> TransportResult<Self> {
        Ok(*native != 0)
    }
}

unsafe impl DdsField for String {
    type Native = *mut c_char;
    fn kind() -> FieldKind {
        FieldKind::Scalar(sys::dds_stream_typecode_primary_DDS_OP_TYPE_STR)
    }
    fn to_field(&self, arena: &mut WriteArena) -> TransportResult<Self::Native> {
        arena.string(self)
    }
    unsafe fn from_field(native: &Self::Native) -> TransportResult<Self> {
        if native.is_null() {
            Ok(String::new())
        } else {
            Ok(unsafe { CStr::from_ptr(*native) }
                .to_string_lossy()
                .into_owned())
        }
    }
}

fn collection_ops<T: DdsField>(count: Option<usize>) -> Vec<u32> {
    let collection = if count.is_some() {
        sys::dds_stream_typecode_primary_DDS_OP_TYPE_ARR
    } else {
        sys::dds_stream_typecode_primary_DDS_OP_TYPE_SEQ
    };
    match T::kind() {
        FieldKind::Scalar(code) => {
            let mut ops = vec![
                sys::dds_stream_opcode_DDS_OP_ADR
                    | collection
                    | ((code & sys::DDS_OP_TYPE_MASK) >> 8)
                    | (code & 0xff),
                0,
            ];
            if let Some(count) = count {
                ops.push(u32::try_from(count).expect("DDS array is too large"));
            }
            ops.push(sys::dds_stream_opcode_DDS_OP_RTS);
            ops
        }
        FieldKind::Composite(child) => {
            let width = if count.is_some() { 5 } else { 4 };
            let mut ops = vec![
                sys::dds_stream_opcode_DDS_OP_ADR
                    | collection
                    | sys::dds_stream_typecode_subtype_DDS_OP_SUBTYPE_STU,
                0,
            ];
            if let Some(count) = count {
                ops.extend([
                    u32::try_from(count).expect("DDS array is too large"),
                    (width << 16) | (width + 1),
                    mem::size_of::<T::Native>() as u32,
                ]);
            } else {
                ops.extend([
                    mem::size_of::<T::Native>() as u32,
                    (width << 16) | (width + 1),
                ]);
            }
            ops.push(sys::dds_stream_opcode_DDS_OP_RTS);
            ops.extend(child);
            ops
        }
    }
}

unsafe impl<T: DdsField> DdsField for Vec<T> {
    type Native = NativeSequence<T::Native>;
    fn kind() -> FieldKind {
        FieldKind::Composite(collection_ops::<T>(None))
    }
    fn to_field(&self, arena: &mut WriteArena) -> TransportResult<Self::Native> {
        u32::try_from(self.len()).map_err(|_| {
            TransportError::BadParameter("DDS sequence exceeds the u32 length limit".into())
        })?;
        let values = self
            .iter()
            .map(|item| item.to_field(arena))
            .collect::<TransportResult<Vec<_>>>()?;
        arena.sequence(values)
    }
    unsafe fn from_field(native: &Self::Native) -> TransportResult<Self> {
        if native.length == 0 {
            return Ok(Vec::new());
        }
        let count = native.length as usize;
        if native.buffer.is_null()
            || !(native.buffer as usize).is_multiple_of(mem::align_of::<T::Native>())
            || count > isize::MAX as usize / mem::size_of::<T::Native>().max(1)
        {
            return Err(TransportError::BadParameter(
                "invalid native DDS sequence".into(),
            ));
        }
        unsafe { slice::from_raw_parts(native.buffer, count) }
            .iter()
            .map(|item| unsafe { T::from_field(item) })
            .collect()
    }
}

unsafe impl<T: DdsField, const N: usize> DdsField for [T; N] {
    type Native = [T::Native; N];
    fn kind() -> FieldKind {
        FieldKind::Composite(collection_ops::<T>(Some(N)))
    }
    fn to_field(&self, arena: &mut WriteArena) -> TransportResult<Self::Native> {
        let values = self
            .iter()
            .map(|item| item.to_field(arena))
            .collect::<TransportResult<Vec<_>>>()?;
        Ok(values
            .try_into()
            .unwrap_or_else(|_| unreachable!("array length is fixed")))
    }
    unsafe fn from_field(native: &Self::Native) -> TransportResult<Self> {
        let values = native
            .iter()
            .map(|item| unsafe { T::from_field(item) })
            .collect::<TransportResult<Vec<_>>>()?;
        Ok(values
            .try_into()
            .unwrap_or_else(|_| unreachable!("array length is fixed")))
    }
}

/// 构建成员指令，随后附加其嵌套指令程序。
#[doc(hidden)]
#[derive(Default)]
pub struct OpsBuilder {
    ops: Vec<u32>,
    children: Vec<(usize, Vec<u32>)>,
}

impl OpsBuilder {
    pub fn field<T: DdsField>(&mut self, offset: usize) {
        let offset = u32::try_from(offset).expect("DDS field offset exceeds u32");
        match T::kind() {
            FieldKind::Scalar(code) => self
                .ops
                .extend([sys::dds_stream_opcode_DDS_OP_ADR | code, offset]),
            FieldKind::Composite(child) => {
                let position = self.ops.len();
                self.ops.extend([
                    sys::dds_stream_opcode_DDS_OP_ADR
                        | sys::dds_stream_typecode_primary_DDS_OP_TYPE_EXT,
                    offset,
                    0,
                ]);
                self.children.push((position, child));
            }
        }
    }
    pub fn finish(mut self) -> Vec<u32> {
        self.ops.push(sys::dds_stream_opcode_DDS_OP_RTS);
        for (position, child) in self.children {
            let jump = u16::try_from(self.ops.len() - position)
                .expect("DDS type program exceeds branch range");
            self.ops[position + 2] = (3 << 16) | u32::from(jump);
            self.ops.extend(child);
        }
        self.ops
    }
}

/// 为声明的 Rust 结构体实现 SDK 的无键原生类型适配器。
#[doc(hidden)]
#[macro_export]
macro_rules! impl_dds_type {
    ($name:ident, $native:ident, $typename:expr, $info:expr, $map:expr, { $($field:ident: $ty:ty),* $(,)? }) => {
        #[doc(hidden)]
        #[repr(C)]
        pub struct $native { $(pub $field: <$ty as $crate::transport::DdsField>::Native),* }
        // 安全性：生成的 C 布局字段及偏移量在转换与描述符构建时
        // 使用相同的 DdsField 实现。
        unsafe impl $crate::transport::DdsType for $name {
            type Native = $native;
            fn type_name() -> &'static str { $typename }
            fn ops() -> Vec<u32> {
                let mut ops = $crate::transport::OpsBuilder::default();
                $(ops.field::<$ty>(std::mem::offset_of!($native, $field));)*
                ops.finish()
            }
            fn type_metadata_blobs() -> Option<(&'static [u8], &'static [u8])> {
                if ($info).is_empty() && ($map).is_empty() { None } else { Some(($info, $map)) }
            }
            fn to_native(&self, arena: &mut $crate::transport::WriteArena) -> $crate::transport::TransportResult<Self::Native> {
                Ok($native { $($field: <$ty as $crate::transport::DdsField>::to_field(&self.$field, arena)?),* })
            }
            unsafe fn from_native(native: &Self::Native) -> $crate::transport::TransportResult<Self> {
                Ok(Self { $($field: unsafe { <$ty as $crate::transport::DdsField>::from_field(&native.$field)? }),* })
            }
        }
        unsafe impl $crate::transport::DdsField for $name {
            type Native = $native;
            fn kind() -> $crate::transport::FieldKind { $crate::transport::FieldKind::Composite(<Self as $crate::transport::DdsType>::ops()) }
            fn to_field(&self, arena: &mut $crate::transport::WriteArena) -> $crate::transport::TransportResult<Self::Native> {
                <Self as $crate::transport::DdsType>::to_native(self, arena)
            }
            unsafe fn from_field(native: &Self::Native) -> $crate::transport::TransportResult<Self> {
                unsafe { <Self as $crate::transport::DdsType>::from_native(native) }
            }
        }
    };
}

#[cfg(test)]
#[path = "serialization.rs"]
mod serialization;
#[cfg(test)]
pub(crate) use serialization::CdrDeserializer;
#[cfg(test)]
pub(crate) use serialization::CdrEncoding;
#[cfg(test)]
pub(crate) use serialization::CdrSerializer;
