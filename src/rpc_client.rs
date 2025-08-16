use anyhow::Result;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio::time::timeout;
use log::{debug, error};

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
}

impl RpcClient {
    pub fn new(url: String, name: String, max_requests_per_second: Option<u32>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_default();

        Self {
            client,
            url,
            name,
            max_requests_per_second,
            request_count: 0,
            last_reset: Instant::now(),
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

        // 发送请求
        let response = timeout(
            Duration::from_secs(10),
            self.client.post(&self.url)
                .json(&request_body)
                .send()
        ).await??;

        let response_time = start.elapsed();
        self.request_count += 1;

        // 解析响应
        let status = response.status();
        if status.is_success() {
            let body: Value = response.json().await?;
            
            if let Some(error) = body.get("error") {
                error!("RPC error from {}: {}", self.name, error);
                Ok(RpcResponse {
                    success: false,
                    data: None,
                    error: Some(error.to_string()),
                    response_time,
                })
            } else {
                debug!("RPC success from {} in {:?}", self.name, response_time);
                Ok(RpcResponse {
                    success: true,
                    data: body.get("result").cloned(),
                    error: None,
                    response_time,
                })
            }
        } else {
            error!("HTTP error from {}: {}", self.name, status);
            Ok(RpcResponse {
                success: false,
                data: None,
                error: Some(format!("HTTP error: {}", status)),
                response_time,
            })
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

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_url(&self) -> &str {
        &self.url
    }
}
