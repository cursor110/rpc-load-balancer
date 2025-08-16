use crate::load_balancer::LoadBalancer;
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, WebSocketStream};
use anyhow::Result;
use log::{debug, error, info, warn};

pub struct WebSocketServer {
    port: u16,
    load_balancer: Arc<LoadBalancer>,
}

impl WebSocketServer {
    pub fn new(port: u16, load_balancer: LoadBalancer) -> Self {
        Self {
            port,
            load_balancer: Arc::new(load_balancer),
        }
    }

    pub async fn start(&self) -> Result<()> {
        let addr = format!("0.0.0.0:{}", self.port);
        let listener = TcpListener::bind(&addr).await?;
        info!("WebSocket server listening on {}", addr);

        loop {
            match listener.accept().await {
                Ok((stream, addr)) => {
                    info!("New connection from: {}", addr);
                    let lb = self.load_balancer.clone();
                    tokio::spawn(async move {
                        if let Err(e) = Self::handle_connection(stream, lb).await {
                            error!("Error handling connection from {}: {}", addr, e);
                        }
                    });
                }
                Err(e) => {
                    error!("Error accepting connection: {}", e);
                }
            }
        }
    }

    async fn handle_connection(
        stream: TcpStream,
        load_balancer: Arc<LoadBalancer>,
    ) -> Result<()> {
        let ws_stream = accept_async(stream).await?;
        Self::handle_websocket(ws_stream, load_balancer).await
    }

    async fn handle_websocket(
        mut ws_stream: WebSocketStream<TcpStream>,
        load_balancer: Arc<LoadBalancer>,
    ) -> Result<()> {
        while let Some(msg) = ws_stream.next().await {
            match msg {
                Ok(msg) => {
                    if let tokio_tungstenite::tungstenite::Message::Text(text) = msg {
                        debug!("Received message: {}", text);
                        
                        match Self::process_message(&text, &load_balancer).await {
                            Ok(response) => {
                                info!("📤 Sending response to client: {}", response);
                                let response_msg = tokio_tungstenite::tungstenite::Message::Text(response);
                                if let Err(e) = ws_stream.send(response_msg).await {
                                    error!("❌ Failed to send response: {}", e);
                                    break;
                                }
                            }
                            Err(e) => {
                                error!("❌ Failed to process message: {}", e);
                                let error_response = json!({
                                    "error": e.to_string(),
                                    "success": false
                                });
                                let error_msg = tokio_tungstenite::tungstenite::Message::Text(
                                    error_response.to_string()
                                );
                                if let Err(e) = ws_stream.send(error_msg).await {
                                    error!("❌ Failed to send error response: {}", e);
                                    break;
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    break;
                }
            }
        }
        Ok(())
    }

    async fn process_message(
        message: &str,
        load_balancer: &LoadBalancer,
    ) -> Result<String> {
        let parsed: Value = serde_json::from_str(message)?;
        
        if let Some(method) = parsed.get("method").and_then(|m| m.as_str()) {
            let params = parsed.get("params").cloned();
            
            info!("📨 Processing RPC method: {} with params: {:?}", method, params);
            
            match method {
                "eth_blockNumber" | "eth_getBalance" | "eth_getBlockByNumber" => {
                    // 处理常见的以太坊RPC方法
                    info!("🔍 Handling Ethereum RPC method: {}", method);
                    let response = load_balancer.send_request(method, params).await?;
                    
                    if response.success {
                        info!("✅ Ethereum RPC method {} completed successfully", method);
                        Ok(json!({
                            "success": true,
                            "result": response.data,
                            "method": method
                        }).to_string())
                    } else {
                        warn!("⚠️ Ethereum RPC method {} failed: {:?}", method, response.error);
                        Ok(json!({
                            "success": false,
                            "error": response.error,
                            "method": method
                        }).to_string())
                    }
                }
                "get_node_status" => {
                    // 获取节点状态
                    let status = load_balancer.get_node_status().await;
                    Ok(json!({
                        "success": true,
                        "result": status,
                        "method": method
                    }).to_string())
                }
                "get_healthy_nodes" => {
                    // 获取健康节点列表
                    let nodes = load_balancer.get_healthy_nodes().await;
                    Ok(json!({
                        "success": true,
                        "result": nodes,
                        "method": method
                    }).to_string())
                }
                "get_connection_stats" => {
                    // 获取WebSocket连接统计信息
                    let stats = load_balancer.get_connection_stats().await;
                    Ok(json!({
                        "success": true,
                        "result": stats,
                        "method": method
                    }).to_string())
                }
                "force_reconnect" => {
                    // 强制重新连接所有WebSocket
                    load_balancer.force_reconnect_all().await;
                    Ok(json!({
                        "success": true,
                        "result": "Reconnection initiated",
                        "method": method
                    }).to_string())
                }
                _ => {
                    // 通用RPC请求转发
                    let response = load_balancer.send_request(method, params).await?;
                    
                    if response.success {
                        Ok(json!({
                            "success": true,
                            "result": response.data,
                            "method": method
                        }).to_string())
                    } else {
                        Ok(json!({
                            "success": false,
                            "error": response.error,
                            "method": method
                        }).to_string())
                    }
                }
            }
        } else {
            Err(anyhow::anyhow!("Invalid message format: missing 'method' field"))
        }
    }
}
