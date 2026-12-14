//! 对应 `example/go2/go2_robot_state_client.cpp`：机器人状态服务读写示例。
//!
//! 进行 `SetReportFreq`、两次 `ServiceSwitch` 与 `ServiceList` 调用，
//! 并打印每次调用的耗时，便于在真机上判断服务响应是否正常。
//!
//! 用法：`cargo run --features go2 --bin go2_robot_state -- [服务名，默认 sport_mode]`

use std::env;
use std::time::Duration;
use std::time::Instant;
use unitree_sdk2::Result;
use unitree_sdk2::robot::go2::robot_state::RobotStateClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> Result<()> {
    let service = env::args()
        .nth(1)
        .unwrap_or_else(|| "sport_mode".to_owned());
    println!("Switch ServiceName: {service}");

    let factory = ChannelFactory::new(0).await?;
    let client = RobotStateClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));

    let started = Instant::now();
    client.set_report_freq(3, 30).await?;
    println!(
        "Call SetReportFreq[3,30] cost: {} us",
        started.elapsed().as_micros()
    );

    tokio::time::sleep(Duration::from_secs(5)).await;

    let started = Instant::now();
    let status = client.service_switch(&service, 0).await?;
    println!(
        "Call ServiceSwitch[{service},0] status: {status}, cost: {} us",
        started.elapsed().as_micros()
    );

    tokio::time::sleep(Duration::from_secs(5)).await;

    let started = Instant::now();
    let status = client.service_switch(&service, 1).await?;
    println!(
        "Call ServiceSwitch[{service},1] status: {status}, cost: {} us",
        started.elapsed().as_micros()
    );

    tokio::time::sleep(Duration::from_secs(5)).await;

    let started = Instant::now();
    let services = client.service_list().await?;
    println!(
        "Call ServiceList cost: {} us, count: {}",
        started.elapsed().as_micros(),
        services.len()
    );
    for service in &services {
        println!(
            "name:{}, status:{}, protect:{}",
            service.name, service.status, service.protect
        );
    }

    factory.close().await
}
