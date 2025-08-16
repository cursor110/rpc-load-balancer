use anyhow::Result;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use std::sync::Arc;
use tokio::time::timeout;
use log::{debug, error, info};
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, WebSocketStream};
use tokio::net::TcpStream;
use url::Url;
use tokio::sync::RwLock;


#[derive(Debug, Clone)]
pub struct RpcResponse {
    pub success: bool,
    pub data: Option<Value>,
    pub error: Option<String>,
    pub response_time: Duration,
}

#[derive(Clone)]
pub struct RpcClient {
    client: reqwest::Client,
    url: String,
    name: String,
    max_requests_per_second: Option<u32>,
    request_count: u32,
    last_reset: Instant,
    pub is_websocket: bool,
    pub websocket_connection: Arc<RwLock<Option<WebSocketConnection>>>,
}

#[derive(Debug)]
pub struct WebSocketConnection {
    write: futures::stream::SplitSink<WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>, tokio_tungstenite::tungstenite::Message>,
    read: futures::stream::SplitStream<WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>>,
    last_used: Instant,
    pub is_healthy: bool,
}

impl WebSocketConnection {
    fn new(ws_stream: WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>) -> Self {
        let (write, read) = ws_stream.split();
        Self {
            write,
            read,
            last_used: Instant::now(),
            is_healthy: true,
        }
    }
}

impl RpcClient {
    pub fn new(url: String, name: String, max_requests_per_second: Option<u32>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_default();

        let is_websocket = url.starts_with("wss://") || url.starts_with("ws://");

        Self {
            client,
            url,
            name,
            max_requests_per_second,
            request_count: 0,
            last_reset: Instant::now(),
            is_websocket,
            websocket_connection: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn send_request(&mut self, method: &str, params: Option<Value>) -> Result<RpcResponse> {
        // 检查请求限制
        if let Some(max_req) = self.max_requests_per_second {
            if self.request_count >= max_req {
                let elapsed = self.last_reset.elapsed();
                if elapsed < Duration::from_secs(1) {
                    return Ok(RpcResponse {
                        success: false,
                        data: None,
                        error: Some("Rate limit exceeded".to_string()),
                        response_time: Duration::ZERO,
                    });
                } else {
                    self.request_count = 0;
                    self.last_reset = Instant::now();
                }
            }
        }

        let start = Instant::now();
        
        // 构建RPC请求
        let request_body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params.unwrap_or(json!([]))
        });

        debug!("Sending RPC request to {}: {}", self.name, method);

        let response_time: Duration;
        let response_result: Result<Value, String>;

        if self.is_websocket {
            // 使用WebSocket连接
            response_result = self.send_websocket_request(&request_body).await;
            response_time = start.elapsed();
        } else {
            // 使用HTTP连接
            response_result = self.send_http_request(&request_body).await;
            response_time = start.elapsed();
        }

        self.request_count += 1;

        match response_result {
            Ok(body) => {
                if let Some(error) = body.get("error") {
                    error!("❌ RPC error from {}: {}", self.name, error);
                    Ok(RpcResponse {
                        success: false,
                        data: None,
                        error: Some(error.to_string()),
                        response_time,
                    })
                } else {
                    info!("✅ RPC request handled by {} in {:?}", self.name, response_time);
                    debug!("📊 Response data from {}: {:?}", self.name, body.get("result"));
                    Ok(RpcResponse {
                        success: true,
                        data: body.get("result").cloned(),
                        error: None,
                        response_time,
                    })
                }
            }
            Err(e) => {
                error!("❌ Request error from {}: {}", self.name, e);
                Ok(RpcResponse {
                    success: false,
                    data: None,
                    error: Some(e),
                    response_time,
                })
            }
        }
    }

    async fn send_websocket_request(&mut self, request_body: &Value) -> Result<Value, String> {
        // 确保有可用的 WebSocket 连接
        self.get_or_create_websocket_connection().await?;
        
        // 获取连接进行通信
        let mut conn_guard = self.websocket_connection.write().await;
        let connection = conn_guard.as_mut().ok_or("No WebSocket connection available")?;
        
        // 发送请求
        let msg = tokio_tungstenite::tungstenite::Message::Text(request_body.to_string());
        if let Err(e) = connection.write.send(msg).await {
            // 连接可能已断开，标记为不健康
            connection.is_healthy = false;
            return Err(format!("Failed to send WebSocket message: {}", e));
        }

        // 等待响应
        let response = match timeout(Duration::from_secs(10), connection.read.next()).await {
            Ok(Some(Ok(msg))) => msg,
            Ok(Some(Err(e))) => {
                connection.is_healthy = false;
                return Err(format!("WebSocket error: {}", e));
            }
            Ok(None) => {
                connection.is_healthy = false;
                return Err("WebSocket connection closed".to_string());
            }
            Err(_) => return Err("WebSocket request timeout".to_string()),
        };

        // 更新最后使用时间
        connection.last_used = Instant::now();

        match response {
            tokio_tungstenite::tungstenite::Message::Text(text) => {
                match serde_json::from_str::<Value>(&text) {
                    Ok(value) => Ok(value),
                    Err(e) => Err(format!("Failed to parse WebSocket response: {}", e)),
                }
            }
            _ => Err("Unexpected WebSocket message type".to_string()),
        }
    }

    async fn get_or_create_websocket_connection(&mut self) -> Result<(), String> {
        let mut conn_guard = self.websocket_connection.write().await;
        
        // 检查现有连接是否健康
        if let Some(ref mut conn) = *conn_guard {
            if conn.is_healthy && conn.last_used.elapsed() < Duration::from_secs(300) { // 5分钟内的连接认为是健康的
                return Ok(());
            }
        }

        // 需要建立新连接
        info!("Establishing new WebSocket connection to {}", self.name);
        
        let url = match Url::parse(&self.url) {
            Ok(url) => url,
            Err(e) => return Err(format!("Invalid WebSocket URL: {}", e)),
        };

        let (ws_stream, _) = match connect_async(url).await {
            Ok(stream) => stream,
            Err(e) => return Err(format!("Failed to connect to WebSocket: {}", e)),
        };

        let new_connection = WebSocketConnection::new(ws_stream);
        *conn_guard = Some(new_connection);
        
        Ok(())
    }

    async fn mark_connection_unhealthy(&mut self) {
        let mut conn_guard = self.websocket_connection.write().await;
        if let Some(ref mut conn) = *conn_guard {
            conn.is_healthy = false;
        }
    }

    pub async fn maintain_connection(&mut self) {
        // 定期维护连接健康状态
        let mut conn_guard = self.websocket_connection.write().await;
        if let Some(ref mut conn) = *conn_guard {
            // 如果连接超过5分钟未使用，标记为不健康
            if conn.last_used.elapsed() > Duration::from_secs(300) {
                conn.is_healthy = false;
            }
        }
    }

    pub async fn check_connection_health(&self) -> bool {
        let conn_guard = self.websocket_connection.read().await;
        if let Some(conn) = conn_guard.as_ref() {
            conn.is_healthy && conn.last_used.elapsed() < Duration::from_secs(300)
        } else {
            false
        }
    }

    pub async fn get_connection_info(&self) -> Option<(bool, Duration)> {
        let conn_guard = self.websocket_connection.read().await;
        conn_guard.as_ref().map(|conn| (conn.is_healthy, conn.last_used.elapsed()))
    }

    pub async fn pre_connect_websocket(&mut self) -> Result<(), String> {
        if !self.is_websocket {
            return Ok(()); // HTTP节点不需要预连接
        }

        info!("Pre-connecting to WSS node: {}", self.name);
        
        // 检查是否已有健康连接
        if self.check_connection_health().await {
            debug!("Already have healthy connection to {}", self.name);
            return Ok(());
        }

        // 建立新连接
        let url = match Url::parse(&self.url) {
            Ok(url) => url,
            Err(e) => return Err(format!("Invalid WebSocket URL: {}", e)),
        };

        let (ws_stream, _) = match connect_async(url).await {
            Ok(stream) => stream,
            Err(e) => return Err(format!("Failed to connect to WebSocket: {}", e)),
        };

        let new_connection = WebSocketConnection::new(ws_stream);
        let mut conn_guard = self.websocket_connection.write().await;
        *conn_guard = Some(new_connection);
        
        info!("✅ Successfully pre-connected to {}", self.name);
        Ok(())
    }

    async fn send_http_request(&self, request_body: &Value) -> Result<Value, String> {
        let response = match timeout(
            Duration::from_secs(10),
            self.client.post(&self.url)
                .json(request_body)
                .send()
        ).await {
            Ok(Ok(resp)) => resp,
            Ok(Err(e)) => return Err(format!("HTTP request failed: {}", e)),
            Err(_) => return Err("HTTP request timeout".to_string()),
        };

        let status = response.status();
        if status.is_success() {
            match response.json::<Value>().await {
                Ok(body) => Ok(body),
                Err(e) => Err(format!("Failed to parse HTTP response: {}", e)),
            }
        } else {
            Err(format!("HTTP error: {}", status))
        }
    }

    pub fn is_healthy(&self) -> bool {
        // 简单的健康检查：检查是否超过请求限制
        if let Some(max_req) = self.max_requests_per_second {
            let elapsed = self.last_reset.elapsed();
            if elapsed >= Duration::from_secs(1) {
                return true; // 重置时间已到
            }
            self.request_count < max_req
        } else {
            true
        }
    }

    pub async fn is_websocket_healthy(&self) -> bool {
        if self.is_websocket {
            self.check_connection_health().await
        } else {
            true // HTTP 节点不需要 WebSocket 健康检查
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_url(&self) -> &str {
        &self.url
    }
}
