//! Native layouts and type descriptors for this SDK's unkeyed DDS messages.
//!
//! Rust values never cross the FFI boundary directly. Generated C-layout values
//! borrow their strings and sequences from a write arena for one native write.

use super::{DdsError, DdsResult};
use cyclonedds_rust_sys as sys;
use std::{
    any::Any,
    ffi::{CStr, CString, c_char},
    mem, ptr, slice,
};

/// A message with a CycloneDDS C representation and an unkeyed descriptor.
///
/// # Safety
/// `Native` must be a C-compatible, all-zero-valid layout with no Rust-owned
/// fields or destructors. `ops` must describe that exact layout, including all
/// nested fields. Conversion must keep every pointer valid through the write
/// arena's lifetime and clone all borrowed native data on receipt.
pub unsafe trait DdsType: Sized + Send + 'static {
    type Native: Sized + 'static;
    fn type_name() -> &'static str;
    fn ops() -> Vec<u32>;
    fn type_metadata_blobs() -> Option<(&'static [u8], &'static [u8])> {
        None
    }
    fn to_native(&self, arena: &mut WriteArena) -> DdsResult<Self::Native>;
    /// # Safety
    /// All native pointers must reference valid, correctly aligned DDS data
    /// for the duration of this call. No returned value may borrow that data.
    unsafe fn from_native(native: &Self::Native) -> DdsResult<Self>;
}

/// Owns temporary allocations referenced by one native sample.
#[derive(Default)]
pub struct WriteArena {
    values: Vec<Box<dyn Any>>,
}

impl WriteArena {
    pub fn new() -> Self {
        Self::default()
    }

    fn string(&mut self, value: &str) -> DdsResult<*mut c_char> {
        let value = CString::new(value).map_err(|_| {
            DdsError::BadParameter("DDS strings cannot contain interior NUL bytes".into())
        })?;
        let pointer = value.as_ptr().cast_mut();
        self.values.push(Box::new(value));
        Ok(pointer)
    }

    fn sequence<T: 'static>(&mut self, mut values: Vec<T>) -> DdsResult<NativeSequence<T>> {
        let length = u32::try_from(values.len()).map_err(|_| {
            DdsError::BadParameter("DDS sequence exceeds the u32 length limit".into())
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

/// CycloneDDS's C sequence header. Its buffer is owned by DDS or a write arena.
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

/// Field conversion used by generated message declarations.
///
/// # Safety
/// The native layout, field kind, and conversion obey `DdsType`'s contract.
#[doc(hidden)]
pub unsafe trait DdsField: Sized {
    type Native: 'static;
    fn kind() -> FieldKind;
    fn to_field(&self, arena: &mut WriteArena) -> DdsResult<Self::Native>;
    /// # Safety
    /// The value and all pointed-to allocations must be valid DDS native data.
    unsafe fn from_field(native: &Self::Native) -> DdsResult<Self>;
}

macro_rules! scalar_fields {
    ($($ty:ty => $code:expr),* $(,)?) => {$(
        unsafe impl DdsField for $ty {
            type Native = Self;
            fn kind() -> FieldKind { FieldKind::Scalar($code) }
            fn to_field(&self, _: &mut WriteArena) -> DdsResult<Self> { Ok(*self) }
            unsafe fn from_field(native: &Self) -> DdsResult<Self> { Ok(*native) }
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

// Use byte storage so even a malformed wire boolean never constructs an
// invalid Rust `bool` before conversion can inspect it.
unsafe impl DdsField for bool {
    type Native = u8;
    fn kind() -> FieldKind {
        FieldKind::Scalar(sys::dds_stream_typecode_primary_DDS_OP_TYPE_1BY)
    }
    fn to_field(&self, _: &mut WriteArena) -> DdsResult<u8> {
        Ok(u8::from(*self))
    }
    unsafe fn from_field(native: &u8) -> DdsResult<Self> {
        Ok(*native != 0)
    }
}

unsafe impl DdsField for String {
    type Native = *mut c_char;
    fn kind() -> FieldKind {
        FieldKind::Scalar(sys::dds_stream_typecode_primary_DDS_OP_TYPE_STR)
    }
    fn to_field(&self, arena: &mut WriteArena) -> DdsResult<Self::Native> {
        arena.string(self)
    }
    unsafe fn from_field(native: &Self::Native) -> DdsResult<Self> {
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
    fn to_field(&self, arena: &mut WriteArena) -> DdsResult<Self::Native> {
        u32::try_from(self.len()).map_err(|_| {
            DdsError::BadParameter("DDS sequence exceeds the u32 length limit".into())
        })?;
        let values = self
            .iter()
            .map(|item| item.to_field(arena))
            .collect::<DdsResult<Vec<_>>>()?;
        arena.sequence(values)
    }
    unsafe fn from_field(native: &Self::Native) -> DdsResult<Self> {
        if native.length == 0 {
            return Ok(Vec::new());
        }
        let count = native.length as usize;
        if native.buffer.is_null()
            || !(native.buffer as usize).is_multiple_of(mem::align_of::<T::Native>())
            || count > isize::MAX as usize / mem::size_of::<T::Native>().max(1)
        {
            return Err(DdsError::BadParameter("invalid native DDS sequence".into()));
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
    fn to_field(&self, arena: &mut WriteArena) -> DdsResult<Self::Native> {
        let values = self
            .iter()
            .map(|item| item.to_field(arena))
            .collect::<DdsResult<Vec<_>>>()?;
        Ok(values
            .try_into()
            .unwrap_or_else(|_| unreachable!("array length is fixed")))
    }
    unsafe fn from_field(native: &Self::Native) -> DdsResult<Self> {
        let values = native
            .iter()
            .map(|item| unsafe { T::from_field(item) })
            .collect::<DdsResult<Vec<_>>>()?;
        Ok(values
            .try_into()
            .unwrap_or_else(|_| unreachable!("array length is fixed")))
    }
}

/// Builds member instructions followed by their nested instruction programs.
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

/// Implements the SDK's unkeyed native type adapter for a declared Rust struct.
#[doc(hidden)]
#[macro_export]
macro_rules! impl_dds_type {
    ($name:ident, $native:ident, $typename:expr, $info:expr, $map:expr, { $($field:ident: $ty:ty),* $(,)? }) => {
        #[doc(hidden)]
        #[repr(C)]
        pub struct $native { $(pub $field: <$ty as $crate::dds::DdsField>::Native),* }
        // SAFETY: the generated C-layout fields and offsets use the same
        // DdsField implementations for conversion and descriptor construction.
        unsafe impl $crate::dds::DdsType for $name {
            type Native = $native;
            fn type_name() -> &'static str { $typename }
            fn ops() -> Vec<u32> {
                let mut ops = $crate::dds::OpsBuilder::default();
                $(ops.field::<$ty>(std::mem::offset_of!($native, $field));)*
                ops.finish()
            }
            fn type_metadata_blobs() -> Option<(&'static [u8], &'static [u8])> {
                if ($info).is_empty() && ($map).is_empty() { None } else { Some(($info, $map)) }
            }
            fn to_native(&self, arena: &mut $crate::dds::WriteArena) -> $crate::dds::DdsResult<Self::Native> {
                Ok($native { $($field: <$ty as $crate::dds::DdsField>::to_field(&self.$field, arena)?),* })
            }
            unsafe fn from_native(native: &Self::Native) -> $crate::dds::DdsResult<Self> {
                Ok(Self { $($field: unsafe { <$ty as $crate::dds::DdsField>::from_field(&native.$field)? }),* })
            }
        }
        unsafe impl $crate::dds::DdsField for $name {
            type Native = $native;
            fn kind() -> $crate::dds::FieldKind { $crate::dds::FieldKind::Composite(<Self as $crate::dds::DdsType>::ops()) }
            fn to_field(&self, arena: &mut $crate::dds::WriteArena) -> $crate::dds::DdsResult<Self::Native> {
                <Self as $crate::dds::DdsType>::to_native(self, arena)
            }
            unsafe fn from_field(native: &Self::Native) -> $crate::dds::DdsResult<Self> {
                unsafe { <Self as $crate::dds::DdsType>::from_native(native) }
            }
        }
    };
}

#[cfg(test)]
#[path = "serialization.rs"]
mod serialization;
#[cfg(test)]
pub(crate) use serialization::{CdrDeserializer, CdrEncoding, CdrSerializer};
