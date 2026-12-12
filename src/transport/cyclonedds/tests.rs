use super::CdrDeserializer;
use super::CdrEncoding;
use super::CdrSerializer;
use super::DataReader;
use super::DataWriter;
use super::DdsField;
use super::DdsType;
use super::DomainParticipant;
use super::History;
use super::Listener;
use super::PresentationAccessScope;
use super::Publisher;
use super::Qos;
use super::Subscriber;
use super::TransportError;
use super::WriteArena;
use crate::protocol::idl::api::Request;
use crate::protocol::idl::ros2::StringMsg;
use crate::transport::ChannelQos;
use std::ffi::CString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

#[test]
fn strings_preserve_nul_rejection_and_lossy_incoming_utf8() {
    let mut arena = WriteArena::new();
    assert!(matches!(
        "before\0after".to_owned().to_field(&mut arena),
        Err(TransportError::BadParameter(_))
    ));
    let text = CString::new(vec![b'a', 0xff, b'b', 0xe4, 0xb8, 0xad]).unwrap();
    let native = text.as_ptr().cast_mut();
    // 测试提供与 DDS 相同的有效、以 NUL 结尾的 C 字符串布局。
    let decoded = unsafe { String::from_field(&native) }.unwrap();
    drop(text);
    assert_eq!(decoded, "a\u{fffd}b中");
    assert_eq!(
        unsafe { String::from_field(&std::ptr::null_mut()) }.unwrap(),
        ""
    );
}

#[test]
fn native_boolean_bytes_are_converted_without_constructing_invalid_rust_bools() {
    assert!(!unsafe { bool::from_field(&0) }.unwrap());
    assert!(unsafe { bool::from_field(&1) }.unwrap());
    assert!(unsafe { bool::from_field(&255) }.unwrap());
}

#[test]
fn reliable_builder_retains_the_previous_one_second_blocking_timeout() {
    use cyclonedds_rust_sys::dds_qget_reliability;
    use cyclonedds_rust_sys::dds_reliability_kind_DDS_RELIABILITY_RELIABLE;
    let unspecified = Qos::create().unwrap();
    let mut kind = 0;
    let mut timeout = 0;
    assert!(!unsafe { dds_qget_reliability(unspecified.as_ptr(), &mut kind, &mut timeout) });
    let qos = Qos::builder().reliable().build().unwrap();
    let cloned = qos.clone();
    drop(qos);
    assert!(unsafe { dds_qget_reliability(cloned.as_ptr(), &mut kind, &mut timeout) });
    assert_eq!(kind, dds_reliability_kind_DDS_RELIABILITY_RELIABLE);
    assert_eq!(timeout, 1_000_000_000);
}

#[test]
fn native_qos_policies_and_property_mutations_preserve_cloned_configuration() {
    use cyclonedds_rust_sys as sys;
    fn property(qos: &Qos) -> Option<(String, bool)> {
        let mut value = std::ptr::null_mut();
        let mut propagate = false;
        if !unsafe {
            sys::dds_qget_prop_propagate(qos.as_ptr(), c"name".as_ptr(), &mut value, &mut propagate)
        } {
            return None;
        }
        let text = unsafe { std::ffi::CStr::from_ptr(value) }
            .to_string_lossy()
            .into_owned();
        unsafe { sys::dds_free(value.cast()) };
        Some((text, propagate))
    }
    fn binary_property(qos: &Qos) -> Option<(Vec<u8>, bool)> {
        let mut value = std::ptr::null_mut();
        let mut length = 0;
        let mut propagate = false;
        if !unsafe {
            sys::dds_qget_bprop_propagate(
                qos.as_ptr(),
                c"binary".as_ptr(),
                &mut value,
                &mut length,
                &mut propagate,
            )
        } {
            return None;
        }
        let bytes = if length == 0 {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(value.cast::<u8>(), length) }.to_vec()
        };
        unsafe { sys::dds_free(value) };
        Some((bytes, propagate))
    }
    let original = Qos::builder()
        .presentation(PresentationAccessScope::Group, true, true)
        .durability_service(History::KeepLast(3), 27, 9, 3)
        .property_propagate("name", "original 名称", true)
        .binary_property_propagate("binary", vec![0, 255, 0], true)
        .build()
        .unwrap();
    let mut changed = original.clone();
    assert!(changed.equals(&original));
    changed.set_property("name", "changed").unwrap();
    changed.set_binary_property("binary", &[9, 8]).unwrap();
    assert!(!changed.equals(&original));
    assert_eq!(property(&original), Some(("original 名称".into(), true)));
    assert_eq!(binary_property(&original), Some((vec![0, 255, 0], true)));
    // CycloneDDS 更新已有属性值时保留其 propagate 标志；
    // 这与迁移前封装库的行为一致。
    assert_eq!(property(&changed), Some(("changed".into(), true)));
    assert_eq!(binary_property(&changed), Some((vec![9, 8], true)));
    changed.unset_property("name").unwrap();
    changed.unset_binary_property("binary").unwrap();
    assert_eq!(property(&changed), None);
    assert_eq!(binary_property(&changed), None);
    changed.set_property("name", "new").unwrap();
    changed.set_binary_property("binary", &[]).unwrap();
    assert_eq!(property(&changed), Some(("new".into(), false)));
    assert_eq!(binary_property(&changed), Some((vec![], false)));
    let mut scope = 0;
    let mut coherent = false;
    let mut ordered = false;
    assert!(unsafe {
        sys::dds_qget_presentation(changed.as_ptr(), &mut scope, &mut coherent, &mut ordered)
    });
    assert_eq!(
        scope,
        sys::dds_presentation_access_scope_kind_DDS_PRESENTATION_GROUP
    );
    assert!(coherent && ordered);
    let (mut cleanup, mut history, mut depth, mut samples, mut instances, mut per_instance) =
        (0, 0, 0, 0, 0, 0);
    assert!(unsafe {
        sys::dds_qget_durability_service(
            changed.as_ptr(),
            &mut cleanup,
            &mut history,
            &mut depth,
            &mut samples,
            &mut instances,
            &mut per_instance,
        )
    });
    assert_eq!(
        (cleanup, history, depth, samples, instances, per_instance),
        (0, sys::dds_history_kind_DDS_HISTORY_KEEP_LAST, 3, 27, 9, 3)
    );
}

#[test]
fn native_cdr_rejects_truncated_strings_and_unexpected_trailing_bytes() {
    let value = StringMsg {
        data: "robot".into(),
    };
    let valid = CdrSerializer::serialize(&value, CdrEncoding::Xcdr1).unwrap();
    for length in 0..valid.len() {
        assert!(
            CdrDeserializer::<StringMsg>::deserialize(&valid[..length], CdrEncoding::Xcdr1)
                .is_err()
        );
    }
    let mut trailing = valid.clone();
    trailing.push(0x7f);
    assert!(CdrDeserializer::<StringMsg>::deserialize(&trailing, CdrEncoding::Xcdr1).is_err());
    let mut unterminated = valid;
    *unterminated.last_mut().unwrap() = b'x';
    assert!(CdrDeserializer::<StringMsg>::deserialize(&unterminated, CdrEncoding::Xcdr1).is_err());
}

#[test]
fn nested_native_buffers_are_owned_after_arena_and_original_are_dropped() {
    use crate::protocol::idl::ros2::PointCloud2;
    use crate::protocol::idl::ros2::PointField;
    let expected = PointCloud2 {
        fields: vec![
            PointField {
                name: "位置 x".into(),
                offset: 0,
                datatype: 7,
                count: 1,
            },
            PointField {
                name: "颜色".into(),
                offset: 4,
                datatype: 2,
                count: 3,
            },
        ],
        data: (0..=255).collect(),
        is_bigendian: true,
        is_dense: true,
        ..Default::default()
    };
    let original = expected.clone();
    let mut arena = WriteArena::new();
    let native = original.to_native(&mut arena).unwrap();
    drop(original);
    let decoded = unsafe { PointCloud2::from_native(&native) }.unwrap();
    drop(arena);
    assert_eq!(decoded, expected);
}

fn require_loopback() {
    assert_eq!(
        std::env::var("CYCLONEDDS_URI").unwrap_or_default().trim(),
        include_str!("../../../config/cyclonedds-loopback.xml").trim(),
        "native DDS tests require the repository loopback configuration"
    );
}

fn wait_until(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !condition() {
        assert!(Instant::now() < deadline, "native DDS condition timed out");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn endpoints_keep_parents_topics_and_listener_alive_and_return_read_loans() {
    require_loopback();
    let participant = DomainParticipant::with_qos(227, None).unwrap();
    let topic = participant
        .create_topic::<Request>(&format!("sdk2_native_owners_{}", std::process::id()))
        .unwrap();
    let publisher = Publisher::with_qos(&participant, None).unwrap();
    let subscriber = Subscriber::with_qos(&participant, None).unwrap();
    let callbacks = Arc::new(AtomicUsize::new(0));
    let callback_owner = callbacks.clone();
    let lifetime = Arc::new(());
    let callback_lifetime = lifetime.clone();
    let lifetime_probe = Arc::downgrade(&lifetime);
    let listener = Listener::builder()
        .on_data_available(move |_| {
            let _retained_until_callback_finishes = &callback_lifetime;
            callback_owner.fetch_add(1, Ordering::SeqCst);
        })
        .build()
        .unwrap();
    let reader =
        DataReader::with_qos_and_listener(&subscriber, &topic, None, Some(&listener)).unwrap();
    let writer = DataWriter::with_qos_and_listener(&publisher, &topic, None, None).unwrap();
    drop(listener);
    drop(lifetime);
    drop(topic);
    drop(publisher);
    drop(subscriber);
    drop(participant);
    assert!(lifetime_probe.upgrade().is_some());
    wait_until(|| {
        let mut status = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe {
                cyclonedds_rust_sys::dds_get_publication_matched_status(
                    writer.entity(),
                    &mut status,
                )
            },
            0
        );
        status.current_count > 0
    });
    wait_until(|| {
        let mut status = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe {
                cyclonedds_rust_sys::dds_get_subscription_matched_status(
                    reader.entity(),
                    &mut status,
                )
            },
            0
        );
        status.current_count > 0
    });
    let expected = Request {
        parameter: "DDS-owned 字符串 🤖".into(),
        binary: vec![0, 1, 128, 255, 0],
        ..Default::default()
    };
    writer.write(&expected).unwrap();
    wait_until(|| callbacks.load(Ordering::SeqCst) > 0);
    {
        let unread = reader.read_mask(0x02 | 0x0c | 0x70).unwrap();
        assert_eq!(unread.iter().next().unwrap().unwrap().data, expected);
        assert_eq!(unread.iter_native().next().unwrap().sample_state(), 0x02);
    }
    assert!(reader.read_mask(0x02 | 0x0c | 0x70).unwrap().is_empty());
    let decoded = {
        let loan = reader.take_loan().unwrap();
        assert_eq!(loan.iter_native().next().unwrap().sample_state(), 0x01);
        loan.iter().next().unwrap().unwrap().data
    };
    assert!(reader.take_loan().unwrap().is_empty());
    drop(reader);
    assert!(lifetime_probe.upgrade().is_none());
    drop(writer);
    assert_eq!(decoded, expected);
}

#[tokio::test]
async fn transient_local_history_reaches_late_joiner_and_records_initial_arrival() {
    for explicit_service in [false, true] {
        let mut builder = Qos::builder().reliable().transient_local().keep_last(2);
        if explicit_service {
            builder = builder.durability_service(History::KeepLast(2), -1, -1, -1);
        }
        let qos = builder.build().unwrap();
        let factory = crate::transport::test_support::factory(
            228,
            ChannelQos {
                writer: Some(qos.clone()),
                reader: Some(qos),
                ..Default::default()
            },
        )
        .await;
        let topic = format!("sdk2_late_joiner_{}_{explicit_service}", std::process::id());
        let writer = factory.publisher::<StringMsg>(&topic).await.unwrap();
        for value in ["discarded", "retained first", "retained second"] {
            writer
                .write(StringMsg { data: value.into() })
                .await
                .unwrap();
        }
        let reader = factory.subscriber::<StringMsg>(&topic).await.unwrap();
        factory.close().await.unwrap();
        // 默认持久性服务历史仅保留最后一个值，独立于写入器普通的 KeepLast(2) 历史。
        // 这两个预期也已通过 cyclonedds 3.0.2 验证。
        let expected: &[&str] = if explicit_service {
            &["retained first", "retained second"]
        } else {
            &["retained second"]
        };
        for expected in expected {
            let value = tokio::time::timeout(Duration::from_secs(5), reader.recv())
                .await
                .unwrap()
                .unwrap();
            assert_eq!(value.data, *expected);
            assert!(reader.last_data_available_time().is_some());
        }
        assert!(
            tokio::time::timeout(Duration::from_millis(20), reader.recv())
                .await
                .is_err()
        );
        writer.close().await.unwrap();
        reader.close().await.unwrap();
    }
}

#[tokio::test]
async fn rejected_nul_write_does_not_break_a_later_large_binary_transfer() {
    let factory = crate::transport::test_support::factory(
        229,
        ChannelQos {
            reader: Some(Qos::builder().reliable().build().unwrap()),
            writer: Some(Qos::builder().reliable().build().unwrap()),
            ..Default::default()
        },
    )
    .await;
    let topic = format!("sdk2_large_binary_{}", std::process::id());
    let reader = factory.subscriber::<Request>(&topic).await.unwrap();
    let writer = factory.publisher::<Request>(&topic).await.unwrap();
    assert!(matches!(
        writer
            .write(Request {
                parameter: "invalid\0text".into(),
                ..Default::default()
            })
            .await,
        Err(crate::Error::Transport(TransportError::BadParameter(_)))
    ));
    assert!(
        tokio::time::timeout(Duration::from_millis(20), reader.recv())
            .await
            .is_err()
    );
    assert!(reader.last_data_available_time().is_none());
    let expected = Request {
        parameter: "large binary payload 机器人".into(),
        binary: (0..1_048_576).map(|index| (index % 256) as u8).collect(),
        ..Default::default()
    };
    writer
        .write_with_wait(expected.clone(), Duration::from_secs(2))
        .await
        .unwrap();
    let received = tokio::time::timeout(Duration::from_secs(5), reader.recv())
        .await
        .unwrap()
        .unwrap();
    writer.close().await.unwrap();
    reader.close().await.unwrap();
    factory.close().await.unwrap();
    // 测试大缓冲区的分配、原生转换和所有权。
    // 同进程 DDS 传输未必会涉及 UDP 分片。
    assert_eq!(received, expected);
}
