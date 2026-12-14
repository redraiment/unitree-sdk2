//! 对应 `unitree_sdk2py/unitree_sdk2py/test/rpc/test_client_example.py`：
//! 直接使用 RPC 客户端访问机器人在线服务。
//!
//! 上游 Python 测试面向 `test` 服务，需要配套的服务端；本仓库不提供 RPC 服务端，
//! 因此示例改为访问机器人已有的服务，默认 `sport`，也可指定任意服务名。
//! 传入 `--lease` 时演示租约申请与生效等待，与 Python 客户端 `enableLease=True` 一致。
//!
//! 用法：`cargo run --bin rpc_client -- [服务名] [--lease]`

use std::env;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::rpc::LeaseClient;
use unitree_sdk2::protocol::rpc::RpcClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> Result<()> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let service = arguments
        .iter()
        .find(|argument| !argument.starts_with("--"))
        .cloned()
        .unwrap_or_else(|| "sport".to_owned());
    let with_lease = arguments.iter().any(|argument| argument == "--lease");

    let factory = ChannelFactory::new(0).await?;
    let mut client = RpcClient::connect(&factory, service.as_str(), "", []).await?;
    client.set_timeout(Duration::from_secs(5));

    println!("client api version: {}", client.api_version());
    println!("server api version: {}", client.server_api_version().await?);
    client.noop().await?;

    if with_lease {
        // 上下文名标识租约所有者，上游使用 `hostname/service/pid`。
        let name = format!("{service}/rpc_client");
        let lease = LeaseClient::connect(&factory, service.as_str(), name).await?;
        lease.wait_applied().await?;
        println!("lease id: {}", lease.id());
        client = client.with_lease(lease);
        client.wait_lease_applied().await?;
    }

    // 无参调用可验证请求/响应链是否通畅，重复调用便于观察超时行为。
    for _ in 0..3 {
        client.noop().await?;
        println!("noop ok");
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    client.close();
    factory.close().await
}
