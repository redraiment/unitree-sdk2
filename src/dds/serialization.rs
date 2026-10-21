//! Test adapters to the native CDR codec; fixtures are generated independently.
use super::{DdsType, WriteArena};
use crate::dds::{DdsError, DdsResult};
use cyclonedds_rust_sys as sys;
use std::{ffi::c_void, marker::PhantomData, mem, ptr, slice};

#[derive(Clone, Copy)]
pub(crate) enum CdrEncoding {
    Xcdr1,
}

struct Descriptor {
    raw: sys::dds_cdrstream_desc,
    _ops: Vec<u32>,
}
impl Descriptor {
    fn new<T: DdsType>() -> Self {
        let ops = T::ops();
        let mut raw = unsafe { mem::zeroed() };
        unsafe {
            sys::dds_cdrstream_desc_init(
                &mut raw,
                &sys::dds_cdrstream_default_allocator,
                mem::size_of::<T::Native>() as u32,
                mem::align_of::<T::Native>() as u32,
                0,
                ops.as_ptr(),
                ptr::null(),
                0,
            );
        }
        Self { raw, _ops: ops }
    }
}
impl Drop for Descriptor {
    fn drop(&mut self) {
        unsafe {
            sys::dds_cdrstream_desc_fini(&mut self.raw, &sys::dds_cdrstream_default_allocator)
        }
    }
}

struct Output(sys::dds_ostream_t);
impl Output {
    fn new() -> Self {
        let mut output = Self(unsafe { mem::zeroed() });
        unsafe {
            sys::dds_ostream_init(&mut output.0, &sys::dds_cdrstream_default_allocator, 0, 1)
        };
        output
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        unsafe { sys::dds_ostream_fini(&mut self.0, &sys::dds_cdrstream_default_allocator) }
    }
}

pub(crate) struct CdrSerializer<T>(PhantomData<T>);
impl<T: DdsType> CdrSerializer<T> {
    pub(crate) fn serialize(sample: &T, _: CdrEncoding) -> DdsResult<Vec<u8>> {
        let descriptor = Descriptor::new::<T>();
        let mut arena = WriteArena::new();
        let native = sample.to_native(&mut arena)?;
        let mut output = Output::new();
        let valid = unsafe {
            sys::dds_stream_write_sample(
                &mut output.0,
                &sys::dds_cdrstream_default_allocator,
                ptr::from_ref(&native).cast(),
                &descriptor.raw,
            )
        };
        if !valid {
            return Err(DdsError::BadParameter(
                "native CDR serialization failed".into(),
            ));
        }
        if output.0.m_index == 0 {
            return Ok(Vec::new());
        }
        Ok(unsafe { slice::from_raw_parts(output.0.m_buffer, output.0.m_index as usize) }.to_vec())
    }
}

struct Decoded<'a, T: DdsType> {
    native: Box<T::Native>,
    descriptor: &'a Descriptor,
}
impl<T: DdsType> Drop for Decoded<'_, T> {
    fn drop(&mut self) {
        unsafe {
            sys::dds_stream_free_sample(
                ptr::from_mut(&mut *self.native).cast(),
                &sys::dds_cdrstream_default_allocator,
                self.descriptor.raw.ops.ops,
            );
        }
    }
}

pub(crate) struct CdrDeserializer<T>(PhantomData<T>);
impl<T: DdsType> CdrDeserializer<T> {
    pub(crate) fn deserialize(data: &[u8], _: CdrEncoding) -> DdsResult<T> {
        let descriptor = Descriptor::new::<T>();
        let size = u32::try_from(data.len())
            .map_err(|_| DdsError::BadParameter("CDR input too large".into()))?;
        let mut data = data.to_vec();
        let mut actual_size = 0;
        let valid = unsafe {
            sys::dds_stream_normalize(
                data.as_mut_ptr().cast(),
                size,
                false,
                1,
                &descriptor.raw,
                false,
                &mut actual_size,
            )
        };
        if !valid || actual_size != size {
            return Err(DdsError::BadParameter("malformed CDR sample".into()));
        }
        // The unsafe DdsType contract guarantees zero-valid, non-owning native
        // storage. The C codec allocates members; this guard always frees them.
        let mut decoded = Decoded::<T> {
            native: Box::new(unsafe { mem::zeroed() }),
            descriptor: &descriptor,
        };
        let mut input = unsafe { mem::zeroed() };
        unsafe {
            sys::dds_istream_init(&mut input, size, data.as_ptr().cast::<c_void>(), 1);
            sys::dds_stream_read_sample(
                &mut input,
                ptr::from_mut(&mut *decoded.native).cast(),
                &sys::dds_cdrstream_default_allocator,
                &descriptor.raw,
            );
            sys::dds_istream_fini(&mut input);
            T::from_native(&decoded.native)
        }
    }
}
