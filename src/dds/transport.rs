//! The native entities used by the asynchronous channel implementation.

use super::error::{check, check_entity};
use super::{DdsError, DdsResult, DdsType, Qos, WriteArena};
use cyclonedds_rust_sys::*;
use std::{
    ffi::{CString, c_void},
    io::Write,
    marker::PhantomData,
    mem::{align_of, size_of},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{self, NonNull},
    sync::Arc,
};

// A child retains every handle whose deletion could invalidate it. In
// particular, retaining the topic also retains its descriptor buffers.
struct Entity {
    handle: dds_entity_t,
    parents: Vec<Arc<Entity>>,
    listener: Option<Listener>,
    descriptor: Option<DescriptorBuffers>,
}

impl Entity {
    fn new(
        handle: dds_entity_t,
        parents: Vec<Arc<Self>>,
        listener: Option<&Listener>,
    ) -> DdsResult<Arc<Self>> {
        Ok(Arc::new(Self {
            handle: check_entity(handle)?,
            parents,
            listener: listener.cloned(),
            descriptor: None,
        }))
    }
}

impl Drop for Entity {
    fn drop(&mut self) {
        // CycloneDDS waits for in-flight callbacks before deletion returns.
        // All callback and ancestor owners therefore remain live during it.
        let result = unsafe { dds_delete(self.handle) };
        if result < 0 {
            let _ = writeln!(
                std::io::stderr(),
                "unitree-sdk2: DDS entity {} could not be deleted ({result})",
                self.handle
            );
            // If native deletion ever fails, leaking these owners is safer
            // than leaving a live native entity with dangling callback data.
            std::mem::forget(self.listener.take());
            std::mem::forget(std::mem::take(&mut self.parents));
            std::mem::forget(self.descriptor.take());
        }
    }
}

struct DescriptorBuffers {
    _ops: Vec<u32>,
    _type_name: CString,
}

pub(crate) struct DomainParticipant {
    inner: Arc<Entity>,
}

impl DomainParticipant {
    pub(crate) fn with_qos(domain: u32, qos: Option<&Qos>) -> DdsResult<Self> {
        let handle = unsafe { dds_create_participant(domain, qos_ptr(qos), ptr::null()) };
        Ok(Self {
            inner: Entity::new(handle, Vec::new(), None)?,
        })
    }

    pub(crate) fn create_topic<T: DdsType>(&self, name: &str) -> DdsResult<Topic<T>> {
        self.topic(name, None)
    }

    pub(crate) fn create_topic_with_qos<T: DdsType>(
        &self,
        name: &str,
        qos: &Qos,
    ) -> DdsResult<Topic<T>> {
        self.topic(name, Some(qos))
    }

    fn topic<T: DdsType>(&self, name: &str, qos: Option<&Qos>) -> DdsResult<Topic<T>> {
        let name = c_string(name)?;
        let type_name = c_string(T::type_name())?;
        let ops = T::ops();
        let mut descriptor: dds_topic_descriptor_t = unsafe { std::mem::zeroed() };
        descriptor.m_size = u32::try_from(size_of::<T::Native>())
            .map_err(|_| DdsError::BadParameter("DDS sample is too large".into()))?;
        descriptor.m_align = u32::try_from(align_of::<T::Native>())
            .map_err(|_| DdsError::BadParameter("DDS sample alignment is too large".into()))?;
        descriptor.m_typename = type_name.as_ptr();
        descriptor.m_nops = u32::try_from(ops.len())
            .map_err(|_| DdsError::BadParameter("DDS type has too many opcodes".into()))?;
        descriptor.m_ops = ops.as_ptr();
        descriptor.m_meta = c"".as_ptr();
        if let Some((info, map)) = T::type_metadata_blobs() {
            descriptor.m_flagset |= DDS_TOPIC_XTYPES_METADATA;
            descriptor.type_information = dds_type_meta_ser {
                data: info.as_ptr(),
                sz: u32::try_from(info.len()).map_err(|_| {
                    DdsError::BadParameter("DDS type information is too large".into())
                })?,
            };
            descriptor.type_mapping = dds_type_meta_ser {
                data: map.as_ptr(),
                sz: u32::try_from(map.len())
                    .map_err(|_| DdsError::BadParameter("DDS type mapping is too large".into()))?,
            };
        }
        let handle = unsafe {
            dds_create_topic(
                self.inner.handle,
                &descriptor,
                name.as_ptr(),
                qos_ptr(qos),
                ptr::null(),
            )
        };
        let entity = Entity {
            handle: check_entity(handle)?,
            parents: vec![self.inner.clone()],
            listener: None,
            descriptor: Some(DescriptorBuffers {
                _ops: ops,
                _type_name: type_name,
            }),
        };
        Ok(Topic {
            inner: Arc::new(entity),
            marker: PhantomData,
        })
    }
}

pub(crate) struct Topic<T> {
    inner: Arc<Entity>,
    marker: PhantomData<fn() -> T>,
}

pub(crate) struct Publisher {
    inner: Arc<Entity>,
}
pub(crate) struct Subscriber {
    inner: Arc<Entity>,
}

impl Publisher {
    pub(crate) fn with_qos(participant: &DomainParticipant, qos: Option<&Qos>) -> DdsResult<Self> {
        let handle =
            unsafe { dds_create_publisher(participant.inner.handle, qos_ptr(qos), ptr::null()) };
        Ok(Self {
            inner: Entity::new(handle, vec![participant.inner.clone()], None)?,
        })
    }
}

impl Subscriber {
    pub(crate) fn with_qos(participant: &DomainParticipant, qos: Option<&Qos>) -> DdsResult<Self> {
        let handle =
            unsafe { dds_create_subscriber(participant.inner.handle, qos_ptr(qos), ptr::null()) };
        Ok(Self {
            inner: Entity::new(handle, vec![participant.inner.clone()], None)?,
        })
    }
}

pub(crate) struct DataWriter<T: DdsType> {
    inner: Arc<Entity>,
    marker: PhantomData<fn() -> T>,
}

impl<T: DdsType> DataWriter<T> {
    pub(crate) fn with_qos_and_listener(
        publisher: &Publisher,
        topic: &Topic<T>,
        qos: Option<&Qos>,
        listener: Option<&Listener>,
    ) -> DdsResult<Self> {
        let handle = unsafe {
            dds_create_writer(
                publisher.inner.handle,
                topic.inner.handle,
                qos_ptr(qos),
                listener_ptr(listener),
            )
        };
        Ok(Self {
            inner: Entity::new(
                handle,
                vec![publisher.inner.clone(), topic.inner.clone()],
                listener,
            )?,
            marker: PhantomData,
        })
    }

    pub(crate) fn write(&self, value: &T) -> DdsResult<()> {
        self.with_native(value, dds_write)
    }

    #[cfg(test)]
    pub(crate) fn dispose(&self, value: &T) -> DdsResult<()> {
        self.with_native(value, dds_dispose)
    }

    #[cfg(test)]
    pub(crate) fn write_dispose(&self, value: &T) -> DdsResult<()> {
        self.with_native(value, dds_writedispose)
    }

    fn with_native(
        &self,
        value: &T,
        operation: unsafe extern "C" fn(dds_entity_t, *const c_void) -> dds_return_t,
    ) -> DdsResult<()> {
        let mut arena = WriteArena::new();
        let native = value.to_native(&mut arena)?;
        // The native value and all pointed-to buffers remain live until the
        // synchronous C call has copied/serialized the sample.
        check(unsafe { operation(self.inner.handle, (&native as *const T::Native).cast()) })
    }

    #[cfg(test)]
    pub(crate) fn entity(&self) -> dds_entity_t {
        self.inner.handle
    }
}

pub(crate) struct DataReader<T: DdsType> {
    inner: Arc<Entity>,
    marker: PhantomData<fn() -> T>,
}

impl<T: DdsType> DataReader<T> {
    #[cfg(test)]
    pub(crate) fn with_qos(
        subscriber: &Subscriber,
        topic: &Topic<T>,
        qos: Option<&Qos>,
    ) -> DdsResult<Self> {
        Self::with_qos_and_listener(subscriber, topic, qos, None)
    }

    pub(crate) fn with_qos_and_listener(
        subscriber: &Subscriber,
        topic: &Topic<T>,
        qos: Option<&Qos>,
        listener: Option<&Listener>,
    ) -> DdsResult<Self> {
        let handle = unsafe {
            dds_create_reader(
                subscriber.inner.handle,
                topic.inner.handle,
                qos_ptr(qos),
                listener_ptr(listener),
            )
        };
        Ok(Self {
            inner: Entity::new(
                handle,
                vec![subscriber.inner.clone(), topic.inner.clone()],
                listener,
            )?,
            marker: PhantomData,
        })
    }

    pub(crate) fn read_mask(&self, mask: u32) -> DdsResult<Loan<'_, T>> {
        self.loan(Some(mask))
    }

    pub(crate) fn take_loan(&self) -> DdsResult<Loan<'_, T>> {
        self.loan(None)
    }

    fn loan(&self, read_mask: Option<u32>) -> DdsResult<Loan<'_, T>> {
        const BATCH: usize = 256;
        let mut loan = Loan {
            reader: self,
            samples: vec![ptr::null_mut(); BATCH],
            // All-zero DDS sample info is valid; the C function fills the
            // entries identified by its nonnegative result.
            infos: vec![unsafe { std::mem::zeroed() }; BATCH],
            count: 0,
        };
        let result = unsafe {
            match read_mask {
                Some(mask) => dds_read_mask(
                    self.inner.handle,
                    loan.samples.as_mut_ptr(),
                    loan.infos.as_mut_ptr(),
                    BATCH,
                    BATCH as u32,
                    mask,
                ),
                None => dds_take(
                    self.inner.handle,
                    loan.samples.as_mut_ptr(),
                    loan.infos.as_mut_ptr(),
                    BATCH,
                    BATCH as u32,
                ),
            }
        };
        check(result)?;
        loan.count = result as usize;
        Ok(loan)
    }

    #[cfg(test)]
    pub(crate) fn entity(&self) -> dds_entity_t {
        self.inner.handle
    }
}

pub(crate) struct Loan<'a, T: DdsType> {
    reader: &'a DataReader<T>,
    samples: Vec<*mut c_void>,
    infos: Vec<dds_sample_info_t>,
    count: usize,
}

impl<T: DdsType> Loan<'_, T> {
    pub(crate) fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub(crate) fn iter_native(&self) -> impl Iterator<Item = NativeSample<'_, T>> {
        self.samples[..self.count]
            .iter()
            .zip(&self.infos[..self.count])
            .filter_map(|(&sample, info)| {
                if !info.valid_data || sample.is_null() {
                    None
                } else {
                    // DdsType's unsafe contract guarantees the descriptor and
                    // native representation agree. The loan owns this memory.
                    Some(NativeSample {
                        data: unsafe { &*sample.cast::<T::Native>() },
                        info,
                    })
                }
            })
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = DdsResult<Sample<T>>> {
        self.iter_native().map(|sample| {
            // Conversion must clone all borrowed native buffers into owned T.
            unsafe { T::from_native(sample.data) }.map(|data| Sample { data })
        })
    }
}

impl<T: DdsType> Drop for Loan<'_, T> {
    fn drop(&mut self) {
        // A non-null buffer is also returned if a future C implementation
        // partially fills an array before reporting a read error.
        if self
            .samples
            .first()
            .is_some_and(|pointer| !pointer.is_null())
        {
            let count = if self.count == 0 {
                self.samples
                    .iter()
                    .take_while(|pointer| !pointer.is_null())
                    .count()
            } else {
                self.count
            };
            let result = unsafe {
                dds_return_loan(
                    self.reader.inner.handle,
                    self.samples.as_mut_ptr(),
                    count as i32,
                )
            };
            if result < 0 {
                let _ = writeln!(
                    std::io::stderr(),
                    "unitree-sdk2: DDS loan return failed ({result})"
                );
            }
        }
    }
}

pub(crate) struct NativeSample<'a, T: DdsType> {
    data: &'a T::Native,
    info: &'a dds_sample_info_t,
}

impl<T: DdsType> NativeSample<'_, T> {
    pub(crate) fn sample_state(&self) -> u32 {
        self.info.sample_state
    }
}

pub(crate) struct Sample<T> {
    pub(crate) data: T,
}

type DataAvailableCallback = Box<dyn Fn(dds_entity_t) + Send + Sync>;
type PublicationMatchedCallback =
    Box<dyn Fn(dds_entity_t, dds_publication_matched_status_t) + Send + Sync>;

#[derive(Default)]
pub(crate) struct ListenerBuilder {
    on_data_available: Option<DataAvailableCallback>,
    on_publication_matched: Option<PublicationMatchedCallback>,
}

struct ListenerInner {
    pointer: NonNull<dds_listener_t>,
    callbacks: Box<ListenerBuilder>,
}

// The listener and its callback table are immutable after construction. Every
// closure is Send + Sync; entities retain the Arc until native deletion ends.
unsafe impl Send for ListenerInner {}
unsafe impl Sync for ListenerInner {}

impl Drop for ListenerInner {
    fn drop(&mut self) {
        unsafe { dds_delete_listener(self.pointer.as_ptr()) };
    }
}

#[derive(Clone)]
pub(crate) struct Listener {
    inner: Arc<ListenerInner>,
}

impl Listener {
    pub(crate) fn builder() -> ListenerBuilder {
        ListenerBuilder::default()
    }
}

impl ListenerBuilder {
    pub(crate) fn on_data_available(
        mut self,
        callback: impl Fn(dds_entity_t) + Send + Sync + 'static,
    ) -> Self {
        self.on_data_available = Some(Box::new(callback));
        self
    }

    pub(crate) fn on_publication_matched(
        mut self,
        callback: impl Fn(dds_entity_t, dds_publication_matched_status_t) + Send + Sync + 'static,
    ) -> Self {
        self.on_publication_matched = Some(Box::new(callback));
        self
    }

    pub(crate) fn build(self) -> DdsResult<Listener> {
        let mut callbacks = Box::new(self);
        let argument = (&mut *callbacks as *mut ListenerBuilder).cast();
        let pointer = NonNull::new(unsafe { dds_create_listener(argument) })
            .ok_or(DdsError::OutOfResources)?;
        let inner = ListenerInner { pointer, callbacks };
        if inner.callbacks.on_data_available.is_some() {
            check(unsafe {
                dds_lset_data_available_arg(
                    pointer.as_ptr(),
                    Some(on_data_available),
                    argument,
                    true,
                )
            })?;
        }
        if inner.callbacks.on_publication_matched.is_some() {
            check(unsafe {
                dds_lset_publication_matched_arg(
                    pointer.as_ptr(),
                    Some(on_publication_matched),
                    argument,
                    true,
                )
            })?;
        }
        Ok(Listener {
            inner: Arc::new(inner),
        })
    }
}

unsafe extern "C" fn on_data_available(entity: dds_entity_t, argument: *mut c_void) {
    // The owning entity retains ListenerInner until callbacks have stopped.
    let callbacks = unsafe { &*argument.cast::<ListenerBuilder>() };
    contain_callback_panic(|| {
        if let Some(callback) = &callbacks.on_data_available {
            callback(entity);
        }
    });
}

unsafe extern "C" fn on_publication_matched(
    entity: dds_entity_t,
    status: dds_publication_matched_status_t,
    argument: *mut c_void,
) {
    let callbacks = unsafe { &*argument.cast::<ListenerBuilder>() };
    contain_callback_panic(|| {
        if let Some(callback) = &callbacks.on_publication_matched {
            callback(entity, status);
        }
    });
}

fn contain_callback_panic(callback: impl FnOnce()) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(callback)) {
        // A custom panic payload may itself panic when dropped. Never let a
        // second unwind cross the C callback boundary either.
        std::mem::forget(payload);
        let _ = writeln!(std::io::stderr(), "unitree-sdk2: DDS listener panicked");
    }
}

fn qos_ptr(qos: Option<&Qos>) -> *const dds_qos_t {
    qos.map_or(ptr::null(), Qos::as_ptr)
}
fn listener_ptr(listener: Option<&Listener>) -> *const dds_listener_t {
    listener.map_or(ptr::null(), |listener| listener.inner.pointer.as_ptr())
}

fn c_string(value: &str) -> DdsResult<CString> {
    CString::new(value).map_err(|_| DdsError::BadParameter("DDS name contains a null byte".into()))
}
