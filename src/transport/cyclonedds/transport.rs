//! 异步通道实现使用的原生实体。

use super::DdsType;
use super::Qos;
use super::TransportError;
use super::TransportResult;
use super::WriteArena;
use super::error::check;
use super::error::check_entity;
use cyclonedds_rust_sys::DDS_TOPIC_XTYPES_METADATA;
use cyclonedds_rust_sys::dds_create_listener;
use cyclonedds_rust_sys::dds_create_participant;
use cyclonedds_rust_sys::dds_create_publisher;
use cyclonedds_rust_sys::dds_create_reader;
use cyclonedds_rust_sys::dds_create_subscriber;
use cyclonedds_rust_sys::dds_create_topic;
use cyclonedds_rust_sys::dds_create_writer;
use cyclonedds_rust_sys::dds_delete;
use cyclonedds_rust_sys::dds_delete_listener;
#[cfg(test)]
use cyclonedds_rust_sys::dds_dispose;
use cyclonedds_rust_sys::dds_entity_t;
use cyclonedds_rust_sys::dds_listener_t;
use cyclonedds_rust_sys::dds_lset_data_available_arg;
use cyclonedds_rust_sys::dds_lset_publication_matched_arg;
use cyclonedds_rust_sys::dds_publication_matched_status_t;
use cyclonedds_rust_sys::dds_qos_t;
use cyclonedds_rust_sys::dds_read_mask;
use cyclonedds_rust_sys::dds_return_loan;
use cyclonedds_rust_sys::dds_return_t;
use cyclonedds_rust_sys::dds_sample_info_t;
use cyclonedds_rust_sys::dds_take;
use cyclonedds_rust_sys::dds_topic_descriptor_t;
use cyclonedds_rust_sys::dds_type_meta_ser;
use cyclonedds_rust_sys::dds_write;
#[cfg(test)]
use cyclonedds_rust_sys::dds_writedispose;
use std::ffi::CString;
use std::ffi::c_void;
use std::io::Write;
use std::marker::PhantomData;
use std::mem::align_of;
use std::mem::size_of;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::ptr;
use std::ptr::NonNull;
use std::sync::Arc;

// 子实体保留所有删除后可能使其失效的句柄。
// 特别是，保留主题也会保留其描述符缓冲区。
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
    ) -> TransportResult<Arc<Self>> {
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
        // CycloneDDS 在删除返回前等待执行中的回调结束。
        // 因此，所有回调及祖先实体的所有者在此期间均保持有效。
        let result = unsafe { dds_delete(self.handle) };
        if result < 0 {
            let _ = writeln!(
                std::io::stderr(),
                "unitree-sdk2: DDS entity {} could not be deleted ({result})",
                self.handle
            );
            // 若原生删除失败，泄漏这些所有者比让仍存活的原生实体
            // 持有悬空回调数据更安全。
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
    pub(crate) fn with_qos(domain: u32, qos: Option<&Qos>) -> TransportResult<Self> {
        let handle = unsafe { dds_create_participant(domain, qos_ptr(qos), ptr::null()) };
        Ok(Self {
            inner: Entity::new(handle, Vec::new(), None)?,
        })
    }

    pub(crate) fn create_topic<T: DdsType>(&self, name: &str) -> TransportResult<Topic<T>> {
        self.topic(name, None)
    }

    pub(crate) fn create_topic_with_qos<T: DdsType>(
        &self,
        name: &str,
        qos: &Qos,
    ) -> TransportResult<Topic<T>> {
        self.topic(name, Some(qos))
    }

    fn topic<T: DdsType>(&self, name: &str, qos: Option<&Qos>) -> TransportResult<Topic<T>> {
        let name = c_string(name)?;
        let type_name = c_string(T::type_name())?;
        let ops = T::ops();
        let mut descriptor: dds_topic_descriptor_t = unsafe { std::mem::zeroed() };
        descriptor.m_size = u32::try_from(size_of::<T::Native>())
            .map_err(|_| TransportError::BadParameter("DDS sample is too large".into()))?;
        descriptor.m_align = u32::try_from(align_of::<T::Native>()).map_err(|_| {
            TransportError::BadParameter("DDS sample alignment is too large".into())
        })?;
        descriptor.m_typename = type_name.as_ptr();
        descriptor.m_nops = u32::try_from(ops.len())
            .map_err(|_| TransportError::BadParameter("DDS type has too many opcodes".into()))?;
        descriptor.m_ops = ops.as_ptr();
        descriptor.m_meta = c"".as_ptr();
        if let Some((info, map)) = T::type_metadata_blobs() {
            descriptor.m_flagset |= DDS_TOPIC_XTYPES_METADATA;
            descriptor.type_information = dds_type_meta_ser {
                data: info.as_ptr(),
                sz: u32::try_from(info.len()).map_err(|_| {
                    TransportError::BadParameter("DDS type information is too large".into())
                })?,
            };
            descriptor.type_mapping = dds_type_meta_ser {
                data: map.as_ptr(),
                sz: u32::try_from(map.len()).map_err(|_| {
                    TransportError::BadParameter("DDS type mapping is too large".into())
                })?,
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
    pub(crate) fn with_qos(
        participant: &DomainParticipant,
        qos: Option<&Qos>,
    ) -> TransportResult<Self> {
        let handle =
            unsafe { dds_create_publisher(participant.inner.handle, qos_ptr(qos), ptr::null()) };
        Ok(Self {
            inner: Entity::new(handle, vec![participant.inner.clone()], None)?,
        })
    }
}

impl Subscriber {
    pub(crate) fn with_qos(
        participant: &DomainParticipant,
        qos: Option<&Qos>,
    ) -> TransportResult<Self> {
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
    ) -> TransportResult<Self> {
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

    pub(crate) fn write(&self, value: &T) -> TransportResult<()> {
        self.with_native(value, dds_write)
    }

    #[cfg(test)]
    pub(crate) fn dispose(&self, value: &T) -> TransportResult<()> {
        self.with_native(value, dds_dispose)
    }

    #[cfg(test)]
    pub(crate) fn write_dispose(&self, value: &T) -> TransportResult<()> {
        self.with_native(value, dds_writedispose)
    }

    fn with_native(
        &self,
        value: &T,
        operation: unsafe extern "C" fn(dds_entity_t, *const c_void) -> dds_return_t,
    ) -> TransportResult<()> {
        let mut arena = WriteArena::new();
        let native = value.to_native(&mut arena)?;
        // 在同步 C 调用完成样本复制或序列化之前，
        // 原生值及其指向的全部缓冲区始终保持有效。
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
    ) -> TransportResult<Self> {
        Self::with_qos_and_listener(subscriber, topic, qos, None)
    }

    pub(crate) fn with_qos_and_listener(
        subscriber: &Subscriber,
        topic: &Topic<T>,
        qos: Option<&Qos>,
        listener: Option<&Listener>,
    ) -> TransportResult<Self> {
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

    pub(crate) fn read_mask(&self, mask: u32) -> TransportResult<Loan<'_, T>> {
        self.loan(Some(mask))
    }

    pub(crate) fn take_loan(&self) -> TransportResult<Loan<'_, T>> {
        self.loan(None)
    }

    fn loan(&self, read_mask: Option<u32>) -> TransportResult<Loan<'_, T>> {
        const BATCH: usize = 256;
        let mut loan = Loan {
            reader: self,
            samples: vec![ptr::null_mut(); BATCH],
            // 全零的 DDS 样本信息有效；C 函数填充的条目数量由其非负返回值指定。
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
                    // DdsType 的不安全契约保证描述符与原生表示一致。
                    // 该内存由借用对象管理。
                    Some(NativeSample {
                        data: unsafe { &*sample.cast::<T::Native>() },
                        info,
                    })
                }
            })
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = TransportResult<Sample<T>>> {
        self.iter_native().map(|sample| {
            // 转换必须将所有借用的原生缓冲区克隆到拥有所有权的 T 中。
            unsafe { T::from_native(sample.data) }.map(|data| Sample { data })
        })
    }
}

impl<T: DdsType> Drop for Loan<'_, T> {
    fn drop(&mut self) {
        // 如果未来的 C 实现先填充部分数组再报告读取错误，
        // 此处也会返回非空缓冲区。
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

// 监听器及其回调表在构造后不可变。每个闭包均满足 Send + Sync；
// 实体保留 Arc，直到原生删除结束。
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

    pub(crate) fn build(self) -> TransportResult<Listener> {
        let mut callbacks = Box::new(self);
        let argument = (&mut *callbacks as *mut ListenerBuilder).cast();
        let pointer = NonNull::new(unsafe { dds_create_listener(argument) })
            .ok_or(TransportError::OutOfResources)?;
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
    // 所属实体保留 ListenerInner，直到所有回调停止。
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
        // 自定义 panic 载荷在析构时也可能触发 panic。
        // 同样不能让第二次栈展开跨越 C 回调边界。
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

fn c_string(value: &str) -> TransportResult<CString> {
    CString::new(value)
        .map_err(|_| TransportError::BadParameter("DDS name contains a null byte".into()))
}
