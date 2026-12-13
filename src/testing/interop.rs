//! 与迁移前 SDK 共享同一份源码的跨进程测试。
//! 将 UNITREE_DDS_PEER_TEST_BINARY 设置为另一版本 SDK 的测试可执行文件可检查互操作性。
//! 未设置时，使用本可执行文件的第二个实例。

use crate::protocol::idl::ros2::StringMsg;
use crate::protocol::idl::test_support::Sample;
use crate::transport::ChannelFactory;
use crate::transport::ChannelQos;
use std::future::Future;
use std::pin::Pin;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use tokio::time::sleep;
use tokio::time::timeout;

const DOMAIN: u32 = 230;
const STEP_TIMEOUT: Duration = Duration::from_secs(15);
type Cleanup = Pin<Box<dyn Future<Output = crate::Result<()>> + Send>>;

struct PeerProcess(Option<Child>);

impl PeerProcess {
    async fn finish(&mut self) {
        timeout(STEP_TIMEOUT, async {
            loop {
                if let Some(status) = self.0.as_mut().unwrap().try_wait().unwrap() {
                    self.0.take();
                    assert!(status.success(), "DDS peer failed: {status}");
                    return;
                }
                sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("DDS peer did not exit");
    }
}

impl Drop for PeerProcess {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            // 即使断言失败或超时导致栈展开，也要回收对端进程。
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn require_loopback() {
    assert_eq!(
        std::env::var("CYCLONEDDS_URI").unwrap_or_default().trim(),
        include_str!("../config/cyclonedds-loopback.xml").trim(),
        "interprocess DDS tests require the repository loopback configuration"
    );
}

async fn exchange(factory: &ChannelFactory, token: &str, peer: bool) -> Vec<Cleanup> {
    let mut cleanup: Vec<Cleanup> = Vec::new();

    // 使用具体类型，使此源码不依赖任一版本的传输 trait 或派生宏。
    macro_rules! exchange_type {
        ($ty:ty) => {{
            let typename = stringify!($ty).replace("::", "_").replace(' ', "");
            let base = format!("sdk2_interop_{token}_{typename}");
            let (incoming, outgoing) = if peer {
                ("request", "reply")
            } else {
                ("reply", "request")
            };
            let reader = factory
                .subscriber::<$ty>(&format!("{base}_{incoming}"))
                .await
                .unwrap();
            let writer = factory
                .publisher::<$ty>(&format!("{base}_{outgoing}"))
                .await
                .unwrap();
            timeout(STEP_TIMEOUT, async {
                while writer.matched_readers() == 0 {
                    sleep(Duration::from_millis(5)).await;
                }
            })
            .await
            .unwrap_or_else(|_| panic!("peer did not match {typename}"));

            for expected in [<$ty as Sample>::sample(&mut 0), <$ty>::default()] {
                if !peer {
                    writer.write(expected.clone()).await.unwrap();
                }
                let received = timeout(STEP_TIMEOUT, reader.recv())
                    .await
                    .unwrap_or_else(|_| panic!("peer did not deliver {typename}"))
                    .unwrap();
                assert_eq!(received, expected, "process boundary for {typename}");
                if peer {
                    writer.write(received).await.unwrap();
                }
            }
            reader.close().await.unwrap();
            // 保留所有写入器，直到父进程发来完成消息，确认收到最后一条回复。
            // 这也能避免析构丢弃异步发送中的数据。
            cleanup.push(Box::pin(writer.close()));
        }};
    }

    {
        exchange_type!(crate::protocol::idl::api::RequestHeader);
        exchange_type!(crate::protocol::idl::api::RequestIdentity);
        exchange_type!(crate::protocol::idl::api::RequestLease);
        exchange_type!(crate::protocol::idl::api::RequestPolicy);
        exchange_type!(crate::protocol::idl::api::Request);
        exchange_type!(crate::protocol::idl::api::ResponseHeader);
        exchange_type!(crate::protocol::idl::api::ResponseStatus);
        exchange_type!(crate::protocol::idl::api::Response);
    }
    {
        exchange_type!(crate::protocol::idl::ros2::Header);
        exchange_type!(crate::protocol::idl::ros2::Imu);
        exchange_type!(crate::protocol::idl::ros2::MapMetaData);
        exchange_type!(crate::protocol::idl::ros2::OccupancyGrid);
        exchange_type!(crate::protocol::idl::ros2::Odometry);
        exchange_type!(crate::protocol::idl::ros2::Point32);
        exchange_type!(crate::protocol::idl::ros2::PointCloud2);
        exchange_type!(crate::protocol::idl::ros2::PointField);
        exchange_type!(crate::protocol::idl::ros2::PointStamped);
        exchange_type!(crate::protocol::idl::ros2::Point);
        exchange_type!(crate::protocol::idl::ros2::Pose2d);
        exchange_type!(crate::protocol::idl::ros2::PoseStamped);
        exchange_type!(crate::protocol::idl::ros2::PoseWithCovarianceStamped);
        exchange_type!(crate::protocol::idl::ros2::PoseWithCovariance);
        exchange_type!(crate::protocol::idl::ros2::Pose);
        exchange_type!(crate::protocol::idl::ros2::QuaternionStamped);
        exchange_type!(crate::protocol::idl::ros2::Quaternion);
        exchange_type!(crate::protocol::idl::ros2::StringMsg);
        exchange_type!(crate::protocol::idl::ros2::Time);
        exchange_type!(crate::protocol::idl::ros2::TwistStamped);
        exchange_type!(crate::protocol::idl::ros2::TwistWithCovarianceStamped);
        exchange_type!(crate::protocol::idl::ros2::TwistWithCovariance);
        exchange_type!(crate::protocol::idl::ros2::Twist);
        exchange_type!(crate::protocol::idl::ros2::Vector3);
    }
    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "h1",
        feature = "a2",
        feature = "as2",
        feature = "g1"
    ))]
    {
        exchange_type!(crate::protocol::idl::go2::AudioData);
        exchange_type!(crate::protocol::idl::go2::BmsCmd);
        exchange_type!(crate::protocol::idl::go2::BmsState);
        exchange_type!(crate::protocol::idl::go2::ConfigChangeStatus);
        exchange_type!(crate::protocol::idl::go2::Error);
        exchange_type!(crate::protocol::idl::go2::Go2FrontVideoData);
        exchange_type!(crate::protocol::idl::go2::HeightMap);
        exchange_type!(crate::protocol::idl::go2::ImuState);
        exchange_type!(crate::protocol::idl::go2::InterfaceConfig);
        exchange_type!(crate::protocol::idl::go2::LidarState);
        exchange_type!(crate::protocol::idl::go2::LowCmd);
        exchange_type!(crate::protocol::idl::go2::LowState);
        exchange_type!(crate::protocol::idl::go2::MotorCmd);
        exchange_type!(crate::protocol::idl::go2::MotorCmds);
        exchange_type!(crate::protocol::idl::go2::MotorState);
        exchange_type!(crate::protocol::idl::go2::MotorStates);
        exchange_type!(crate::protocol::idl::go2::PathPoint);
        exchange_type!(crate::protocol::idl::go2::Req);
        exchange_type!(crate::protocol::idl::go2::Res);
        exchange_type!(crate::protocol::idl::go2::SportModeCmd);
        exchange_type!(crate::protocol::idl::go2::SportModeState);
        exchange_type!(crate::protocol::idl::go2::TimeSpec);
        exchange_type!(crate::protocol::idl::go2::UwbState);
        exchange_type!(crate::protocol::idl::go2::UwbSwitch);
        exchange_type!(crate::protocol::idl::go2::VoxelMapCompressed);
        exchange_type!(crate::protocol::idl::go2::WirelessController);
    }
    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    {
        exchange_type!(crate::protocol::idl::hg::AgvBmsState);
        exchange_type!(crate::protocol::idl::hg::BmsCmd);
        exchange_type!(crate::protocol::idl::hg::BmsState);
        exchange_type!(crate::protocol::idl::hg::HandCmd);
        exchange_type!(crate::protocol::idl::hg::HandState);
        exchange_type!(crate::protocol::idl::hg::ImuState);
        exchange_type!(crate::protocol::idl::hg::LowCmd);
        exchange_type!(crate::protocol::idl::hg::LowState);
        exchange_type!(crate::protocol::idl::hg::MainBoardState);
        exchange_type!(crate::protocol::idl::hg::MotorCmd);
        exchange_type!(crate::protocol::idl::hg::MotorState);
        exchange_type!(crate::protocol::idl::hg::PressSensorState);
        exchange_type!(crate::protocol::idl::hg::SportModeState);
    }
    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    {
        exchange_type!(crate::protocol::idl::hg_doubleimu::DoubleImuState);
    }
    cleanup
}

async fn close_all(cleanup: Vec<Cleanup>) {
    for close in cleanup {
        close.await.unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn peer() {
    let Ok(token) = std::env::var("UNITREE_DDS_INTEROP_PEER") else {
        return;
    };
    require_loopback();
    timeout(Duration::from_secs(90), async {
        let factory = ChannelFactory::with_qos(DOMAIN, ChannelQos::default())
            .await
            .unwrap();
        let completion = factory
            .subscriber::<StringMsg>(&format!("sdk2_interop_{token}_complete"))
            .await
            .unwrap();
        let cleanup = exchange(&factory, &token, true).await;
        let done = timeout(STEP_TIMEOUT, completion.recv())
            .await
            .expect("parent did not confirm receipt")
            .unwrap();
        assert_eq!(done.data, token);
        completion.close().await.unwrap();
        close_all(cleanup).await;
        factory.close().await.unwrap();
    })
    .await
    .expect("DDS peer exceeded its overall deadline");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn all_enabled_messages_cross_process_boundary() {
    require_loopback();
    let token = format!(
        "{}_{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let binary = std::env::var_os("UNITREE_DDS_PEER_TEST_BINARY")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::current_exe().unwrap());
    let child = Command::new(binary)
        .args([
            "--exact",
            "interop_tests::peer",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("UNITREE_DDS_INTEROP_PEER", &token)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("cannot launch DDS peer test executable");
    let mut child = PeerProcess(Some(child));

    timeout(Duration::from_secs(90), async {
        let factory = ChannelFactory::with_qos(DOMAIN, ChannelQos::default())
            .await
            .unwrap();
        let completion = factory
            .publisher::<StringMsg>(&format!("sdk2_interop_{token}_complete"))
            .await
            .unwrap();
        let cleanup = exchange(&factory, &token, false).await;
        timeout(STEP_TIMEOUT, async {
            while completion.matched_readers() == 0 {
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("peer completion reader did not match");
        completion.write(StringMsg { data: token }).await.unwrap();
        child.finish().await;
        completion.close().await.unwrap();
        close_all(cleanup).await;
        factory.close().await.unwrap();
    })
    .await
    .expect("interprocess DDS test exceeded its overall deadline");
}
