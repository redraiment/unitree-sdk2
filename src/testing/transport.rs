//! DDS 测试的回环工厂：先校验回环配置，再创建参与者。

use crate::transport::ChannelFactory;
use crate::transport::ChannelQos;

const LOOPBACK_XML: &str = include_str!("../../tests/fixtures/cyclonedds-loopback.xml");

fn is_loopback_config(value: Option<&str>) -> bool {
    value.is_some_and(|xml| xml.trim() == LOOPBACK_XML.trim())
}

pub(crate) async fn factory(domain_id: u32, qos: ChannelQos) -> ChannelFactory {
    // 在创建原生实体前检查：这些测试绝不能回退到自动选择网络接口。
    // 测试启动器在进程启动前设置环境变量；测试本身不修改全局环境状态。
    let config = std::env::var("CYCLONEDDS_URI").ok();
    assert!(
        is_loopback_config(config.as_deref()),
        "DDS tests require the loopback XML in CYCLONEDDS_URI; run cargo xtask check or follow the README test commands"
    );
    ChannelFactory::with_qos(domain_id, qos).await.unwrap()
}

#[test]
fn native_tests_require_the_exact_loopback_configuration() {
    assert!(is_loopback_config(Some(LOOPBACK_XML)));
    assert!(is_loopback_config(Some(LOOPBACK_XML.trim())));
    assert!(!is_loopback_config(None));
    assert!(!is_loopback_config(Some("")));
    assert!(!is_loopback_config(Some("<CycloneDDS/>")));
    assert!(!is_loopback_config(Some(
        &LOOPBACK_XML.replace("127.0.0.1", "192.168.123.10")
    )));
}
