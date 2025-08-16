use anyhow::Result;
use log::info;

mod config;
mod load_balancer;
mod rpc_client;
mod websocket_server;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    env_logger::init();
    info!("Starting RPC Load Balancer...");

    // 加载配置
    let config = config::Config::load()?;
    info!("Configuration loaded successfully");

    // 创建负载均衡器
    let lb = load_balancer::LoadBalancer::new(config.rpc_nodes).await?;
    info!("Load balancer initialized with {} nodes", lb.node_count_async().await);

    // 启动连接维护
    lb.start_connection_maintenance().await;
    info!("WebSocket connection maintenance started");

    // 预连接所有WSS节点
    lb.pre_connect_all_wss().await;
    info!("WSS nodes pre-connection initiated");

    // 启动WebSocket服务器
    let server = websocket_server::WebSocketServer::new(config.websocket_port, lb);
    info!("Starting WebSocket server on port {}", config.websocket_port);
    
    server.start().await?;

    Ok(())
}
