//! Immutable QoS settings for channel participants and endpoints.

use super::{DdsError, DdsResult};
use cyclonedds_rust_sys::*;
use std::{ffi::CString, ptr::NonNull, sync::Arc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reliability {
    BestEffort,
    Reliable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    Volatile,
    TransientLocal,
    Transient,
    Persistent,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    KeepLast(i32),
    KeepAll,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ownership {
    Shared,
    Exclusive,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liveliness {
    Automatic,
    ManualByParticipant,
    ManualByTopic,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestinationOrder {
    ByReceptionTimestamp,
    BySourceTimestamp,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataRepresentation {
    Xcdr1,
    Xml,
    Xcdr2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentationAccessScope {
    Instance,
    Topic,
    Group,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IgnoreLocalKind {
    None,
    Participant,
    Process,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeConsistency {
    DisallowTypeCoercion,
    AllowTypeCoercion,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeConsistencyPolicy {
    pub kind: TypeConsistency,
    pub ignore_sequence_bounds: bool,
    pub ignore_string_bounds: bool,
    pub ignore_member_names: bool,
    pub prevent_type_widening: bool,
    pub force_type_validation: bool,
}

struct QosInner(NonNull<dds_qos_t>);

// Shared QoS is immutable, and each native entity constructor only reads and
// copies it. Property mutations first obtain unique ownership of a native copy.
unsafe impl Send for QosInner {}
unsafe impl Sync for QosInner {}

impl Drop for QosInner {
    fn drop(&mut self) {
        unsafe { dds_delete_qos(self.0.as_ptr()) };
    }
}

/// Native DDS QoS. Clones share policies until a property is modified.
///
/// Unspecified policies use CycloneDDS defaults. Durations in the builder are
/// nanoseconds; `i64::MAX` means infinite, following the native DDS API.
#[derive(Clone)]
pub struct Qos {
    inner: Arc<QosInner>,
}

impl Qos {
    pub fn builder() -> QosBuilder {
        QosBuilder::default()
    }

    pub fn create() -> DdsResult<Self> {
        Self::builder().build()
    }

    pub fn as_ptr(&self) -> *const dds_qos_t {
        self.inner.0.as_ptr()
    }

    pub fn equals(&self, other: &Self) -> bool {
        unsafe { dds_qos_equal(self.as_ptr(), other.as_ptr()) }
    }

    fn as_mut_ptr(&mut self) -> DdsResult<*mut dds_qos_t> {
        if Arc::get_mut(&mut self.inner).is_none() {
            let pointer =
                NonNull::new(unsafe { dds_create_qos() }).ok_or(DdsError::OutOfResources)?;
            let owned = QosInner(pointer);
            super::error::check(unsafe { dds_copy_qos(pointer.as_ptr(), self.as_ptr()) })?;
            self.inner = Arc::new(owned);
        }
        Ok(self.inner.0.as_ptr())
    }

    pub fn set_property(&mut self, name: &str, value: &str) -> DdsResult<()> {
        self.set_property_propagate(name, value, false)
    }

    pub fn set_property_propagate(
        &mut self,
        name: &str,
        value: &str,
        propagate: bool,
    ) -> DdsResult<()> {
        let name = c_string(name.into())?;
        let value = c_string(value.into())?;
        unsafe {
            dds_qset_prop_propagate(self.as_mut_ptr()?, name.as_ptr(), value.as_ptr(), propagate)
        };
        Ok(())
    }

    pub fn unset_property(&mut self, name: &str) -> DdsResult<()> {
        let name = c_string(name.into())?;
        unsafe { dds_qunset_prop(self.as_mut_ptr()?, name.as_ptr()) };
        Ok(())
    }

    pub fn set_binary_property(&mut self, name: &str, value: &[u8]) -> DdsResult<()> {
        self.set_binary_property_propagate(name, value, false)
    }

    pub fn set_binary_property_propagate(
        &mut self,
        name: &str,
        value: &[u8],
        propagate: bool,
    ) -> DdsResult<()> {
        let name = c_string(name.into())?;
        unsafe {
            dds_qset_bprop_propagate(
                self.as_mut_ptr()?,
                name.as_ptr(),
                value.as_ptr().cast(),
                value.len(),
                propagate,
            )
        };
        Ok(())
    }

    pub fn unset_binary_property(&mut self, name: &str) -> DdsResult<()> {
        let name = c_string(name.into())?;
        unsafe { dds_qunset_bprop(self.as_mut_ptr()?, name.as_ptr()) };
        Ok(())
    }
}

/// Builds policies for [`super::super::channel::ChannelQos`].
///
/// DDS checks consistency between policies when creating each entity.
#[derive(Default)]
pub struct QosBuilder {
    reliability: Option<(Reliability, i64)>,
    durability: Option<Durability>,
    history: Option<History>,
    deadline: Option<i64>,
    lifespan: Option<i64>,
    latency_budget: Option<i64>,
    ownership: Option<Ownership>,
    ownership_strength: Option<i32>,
    liveliness: Option<(Liveliness, i64)>,
    destination_order: Option<DestinationOrder>,
    writer_data_lifecycle: Option<bool>,
    reader_data_lifecycle: Option<(i64, i64)>,
    transport_priority: Option<i32>,
    resource_limits: Option<(i32, i32, i32)>,
    time_based_filter: Option<i64>,
    partition: Option<String>,
    entity_name: Option<String>,
    userdata: Option<Vec<u8>>,
    topicdata: Option<Vec<u8>>,
    groupdata: Option<Vec<u8>>,
    data_representation: Option<Vec<DataRepresentation>>,
    presentation: Option<(PresentationAccessScope, bool, bool)>,
    durability_service: Option<(History, i32, i32, i32)>,
    ignore_local: Option<IgnoreLocalKind>,
    writer_batching: Option<bool>,
    type_consistency: Option<TypeConsistencyPolicy>,
    psmx_instances: Option<Vec<String>>,
    properties: Vec<(String, String, bool)>,
    binary_properties: Vec<(String, Vec<u8>, bool)>,
}

macro_rules! setter {
    ($name:ident, $ty:ty) => {
        pub fn $name(mut self, value: $ty) -> Self {
            self.$name = Some(value);
            self
        }
    };
}

impl QosBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reliability(mut self, kind: Reliability, max_blocking_time: i64) -> Self {
        self.reliability = Some((kind, max_blocking_time));
        self
    }
    /// Reliable delivery with a one-second maximum blocking time.
    pub fn reliable(self) -> Self {
        self.reliability(Reliability::Reliable, 1_000_000_000)
    }
    pub fn best_effort(self) -> Self {
        self.reliability(Reliability::BestEffort, 0)
    }
    setter!(durability, Durability);
    pub fn transient_local(self) -> Self {
        self.durability(Durability::TransientLocal)
    }
    pub fn volatile(self) -> Self {
        self.durability(Durability::Volatile)
    }
    setter!(history, History);
    pub fn keep_last(self, depth: i32) -> Self {
        self.history(History::KeepLast(depth))
    }
    pub fn keep_all(self) -> Self {
        self.history(History::KeepAll)
    }
    setter!(deadline, i64);
    setter!(lifespan, i64);
    setter!(latency_budget, i64);
    setter!(ownership, Ownership);
    setter!(ownership_strength, i32);
    pub fn liveliness(mut self, kind: Liveliness, lease_duration: i64) -> Self {
        self.liveliness = Some((kind, lease_duration));
        self
    }
    setter!(destination_order, DestinationOrder);
    setter!(writer_data_lifecycle, bool);
    pub fn reader_data_lifecycle(
        mut self,
        autopurge_nowriter_delay: i64,
        autopurge_disposed_delay: i64,
    ) -> Self {
        self.reader_data_lifecycle = Some((autopurge_nowriter_delay, autopurge_disposed_delay));
        self
    }
    setter!(transport_priority, i32);
    pub fn resource_limits(
        mut self,
        max_samples: i32,
        max_instances: i32,
        max_samples_per_instance: i32,
    ) -> Self {
        self.resource_limits = Some((max_samples, max_instances, max_samples_per_instance));
        self
    }
    setter!(time_based_filter, i64);
    pub fn partition(mut self, value: impl Into<String>) -> Self {
        self.partition = Some(value.into());
        self
    }
    pub fn entity_name(mut self, value: impl Into<String>) -> Self {
        self.entity_name = Some(value.into());
        self
    }
    setter!(userdata, Vec<u8>);
    setter!(topicdata, Vec<u8>);
    setter!(groupdata, Vec<u8>);
    setter!(data_representation, Vec<DataRepresentation>);
    pub fn presentation(
        mut self,
        access_scope: PresentationAccessScope,
        coherent_access: bool,
        ordered_access: bool,
    ) -> Self {
        self.presentation = Some((access_scope, coherent_access, ordered_access));
        self
    }
    pub fn durability_service(
        mut self,
        history: History,
        max_samples: i32,
        max_instances: i32,
        max_samples_per_instance: i32,
    ) -> Self {
        self.durability_service = Some((
            history,
            max_samples,
            max_instances,
            max_samples_per_instance,
        ));
        self
    }
    setter!(ignore_local, IgnoreLocalKind);
    setter!(writer_batching, bool);
    setter!(type_consistency, TypeConsistencyPolicy);
    setter!(psmx_instances, Vec<String>);
    pub fn enable_iceoryx(self) -> Self {
        self.psmx_instances(vec!["iceoryx".into()])
    }
    pub fn property(self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.property_propagate(name, value, false)
    }
    pub fn property_propagate(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
        propagate: bool,
    ) -> Self {
        self.properties.push((name.into(), value.into(), propagate));
        self
    }
    pub fn binary_property(self, name: impl Into<String>, value: Vec<u8>) -> Self {
        self.binary_property_propagate(name, value, false)
    }
    pub fn binary_property_propagate(
        mut self,
        name: impl Into<String>,
        value: Vec<u8>,
        propagate: bool,
    ) -> Self {
        self.binary_properties.push((name.into(), value, propagate));
        self
    }

    pub fn build(self) -> DdsResult<Qos> {
        let pointer = NonNull::new(unsafe { dds_create_qos() }).ok_or(DdsError::OutOfResources)?;
        // Install an owner before any fallible string conversion.
        let inner = QosInner(pointer);
        let pointer = pointer.as_ptr();
        // Setters copy strings and byte buffers into the native QoS object.
        unsafe {
            if let Some((kind, duration)) = self.reliability {
                let kind = match kind {
                    Reliability::BestEffort => dds_reliability_kind_DDS_RELIABILITY_BEST_EFFORT,
                    Reliability::Reliable => dds_reliability_kind_DDS_RELIABILITY_RELIABLE,
                };
                dds_qset_reliability(pointer, kind, duration);
            }
            if let Some(kind) = self.durability {
                let kind = match kind {
                    Durability::Volatile => dds_durability_kind_DDS_DURABILITY_VOLATILE,
                    Durability::TransientLocal => {
                        dds_durability_kind_DDS_DURABILITY_TRANSIENT_LOCAL
                    }
                    Durability::Transient => dds_durability_kind_DDS_DURABILITY_TRANSIENT,
                    Durability::Persistent => dds_durability_kind_DDS_DURABILITY_PERSISTENT,
                };
                dds_qset_durability(pointer, kind);
            }
            if let Some(kind) = self.history {
                match kind {
                    History::KeepLast(depth) => {
                        dds_qset_history(pointer, dds_history_kind_DDS_HISTORY_KEEP_LAST, depth)
                    }
                    History::KeepAll => {
                        dds_qset_history(pointer, dds_history_kind_DDS_HISTORY_KEEP_ALL, 0)
                    }
                }
            }
            if let Some(value) = self.deadline {
                dds_qset_deadline(pointer, value);
            }
            if let Some(value) = self.lifespan {
                dds_qset_lifespan(pointer, value);
            }
            if let Some(value) = self.latency_budget {
                dds_qset_latency_budget(pointer, value);
            }
            if let Some(kind) = self.ownership {
                let kind = match kind {
                    Ownership::Shared => dds_ownership_kind_DDS_OWNERSHIP_SHARED,
                    Ownership::Exclusive => dds_ownership_kind_DDS_OWNERSHIP_EXCLUSIVE,
                };
                dds_qset_ownership(pointer, kind);
            }
            if let Some(value) = self.ownership_strength {
                dds_qset_ownership_strength(pointer, value);
            }
            if let Some((kind, duration)) = self.liveliness {
                let kind = match kind {
                    Liveliness::Automatic => dds_liveliness_kind_DDS_LIVELINESS_AUTOMATIC,
                    Liveliness::ManualByParticipant => {
                        dds_liveliness_kind_DDS_LIVELINESS_MANUAL_BY_PARTICIPANT
                    }
                    Liveliness::ManualByTopic => dds_liveliness_kind_DDS_LIVELINESS_MANUAL_BY_TOPIC,
                };
                dds_qset_liveliness(pointer, kind, duration);
            }
            if let Some(kind) = self.destination_order {
                let kind = match kind {
                    DestinationOrder::ByReceptionTimestamp => {
                        dds_destination_order_kind_DDS_DESTINATIONORDER_BY_RECEPTION_TIMESTAMP
                    }
                    DestinationOrder::BySourceTimestamp => {
                        dds_destination_order_kind_DDS_DESTINATIONORDER_BY_SOURCE_TIMESTAMP
                    }
                };
                dds_qset_destination_order(pointer, kind);
            }
            if let Some(value) = self.writer_data_lifecycle {
                dds_qset_writer_data_lifecycle(pointer, value);
            }
            if let Some((nowriter, disposed)) = self.reader_data_lifecycle {
                dds_qset_reader_data_lifecycle(pointer, nowriter, disposed);
            }
            if let Some(value) = self.transport_priority {
                dds_qset_transport_priority(pointer, value);
            }
            if let Some((samples, instances, per_instance)) = self.resource_limits {
                dds_qset_resource_limits(pointer, samples, instances, per_instance);
            }
            if let Some(value) = self.time_based_filter {
                dds_qset_time_based_filter(pointer, value);
            }
            if let Some(value) = self.partition {
                dds_qset_partition1(pointer, c_string(value)?.as_ptr());
            }
            if let Some(value) = self.entity_name {
                dds_qset_entity_name(pointer, c_string(value)?.as_ptr());
            }
            if let Some(value) = self.userdata {
                dds_qset_userdata(pointer, value.as_ptr().cast(), value.len());
            }
            if let Some(value) = self.topicdata {
                dds_qset_topicdata(pointer, value.as_ptr().cast(), value.len());
            }
            if let Some(value) = self.groupdata {
                dds_qset_groupdata(pointer, value.as_ptr().cast(), value.len());
            }
            if let Some((scope, coherent, ordered)) = self.presentation {
                let scope = match scope {
                    PresentationAccessScope::Instance => {
                        dds_presentation_access_scope_kind_DDS_PRESENTATION_INSTANCE
                    }
                    PresentationAccessScope::Topic => {
                        dds_presentation_access_scope_kind_DDS_PRESENTATION_TOPIC
                    }
                    PresentationAccessScope::Group => {
                        dds_presentation_access_scope_kind_DDS_PRESENTATION_GROUP
                    }
                };
                dds_qset_presentation(pointer, scope, coherent, ordered);
            }
            if let Some((history, samples, instances, per_instance)) = self.durability_service {
                let (kind, depth) = match history {
                    History::KeepLast(depth) => (dds_history_kind_DDS_HISTORY_KEEP_LAST, depth),
                    History::KeepAll => (dds_history_kind_DDS_HISTORY_KEEP_ALL, 0),
                };
                dds_qset_durability_service(
                    pointer,
                    0,
                    kind,
                    depth,
                    samples,
                    instances,
                    per_instance,
                );
            }
            if let Some(kind) = self.ignore_local {
                let kind = match kind {
                    IgnoreLocalKind::None => dds_ignorelocal_kind_DDS_IGNORELOCAL_NONE,
                    IgnoreLocalKind::Participant => {
                        dds_ignorelocal_kind_DDS_IGNORELOCAL_PARTICIPANT
                    }
                    IgnoreLocalKind::Process => dds_ignorelocal_kind_DDS_IGNORELOCAL_PROCESS,
                };
                dds_qset_ignorelocal(pointer, kind);
            }
            if let Some(value) = self.writer_batching {
                dds_qset_writer_batching(pointer, value);
            }
            if let Some(policy) = self.type_consistency {
                let kind = match policy.kind {
                    TypeConsistency::DisallowTypeCoercion => {
                        dds_type_consistency_kind_DDS_TYPE_CONSISTENCY_DISALLOW_TYPE_COERCION
                    }
                    TypeConsistency::AllowTypeCoercion => {
                        dds_type_consistency_kind_DDS_TYPE_CONSISTENCY_ALLOW_TYPE_COERCION
                    }
                };
                dds_qset_type_consistency(
                    pointer,
                    kind,
                    policy.ignore_sequence_bounds,
                    policy.ignore_string_bounds,
                    policy.ignore_member_names,
                    policy.prevent_type_widening,
                    policy.force_type_validation,
                );
            }
            if let Some(value) = self.data_representation {
                let representations: Vec<dds_data_representation_id_t> = value
                    .into_iter()
                    .map(|kind| match kind {
                        DataRepresentation::Xcdr1 => DDS_DATA_REPRESENTATION_XCDR1 as _,
                        DataRepresentation::Xml => DDS_DATA_REPRESENTATION_XML as _,
                        DataRepresentation::Xcdr2 => DDS_DATA_REPRESENTATION_XCDR2 as _,
                    })
                    .collect();
                dds_qset_data_representation(
                    pointer,
                    representations.len() as u32,
                    representations.as_ptr(),
                );
            }
            if let Some(values) = self.psmx_instances {
                let names = values
                    .into_iter()
                    .map(c_string)
                    .collect::<DdsResult<Vec<_>>>()?;
                let mut pointers: Vec<_> = names.iter().map(|name| name.as_ptr()).collect();
                dds_qset_psmx_instances(pointer, pointers.len() as u32, pointers.as_mut_ptr());
            }
            for (name, value, propagate) in self.properties {
                let name = c_string(name)?;
                let value = c_string(value)?;
                dds_qset_prop_propagate(pointer, name.as_ptr(), value.as_ptr(), propagate);
            }
            for (name, value, propagate) in self.binary_properties {
                let name = c_string(name)?;
                dds_qset_bprop_propagate(
                    pointer,
                    name.as_ptr(),
                    value.as_ptr().cast(),
                    value.len(),
                    propagate,
                );
            }
        }
        Ok(Qos {
            inner: Arc::new(inner),
        })
    }
}

fn c_string(value: String) -> DdsResult<CString> {
    CString::new(value)
        .map_err(|_| DdsError::BadParameter("QoS string contains a null byte".into()))
}
