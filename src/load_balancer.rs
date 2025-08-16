use crate::config::{RpcNode, LoadBalancingStrategy};
use crate::rpc_client::{RpcClient, RpcResponse};
use anyhow::Result;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::RwLock;
use log::{debug, info, warn, error};
use tokio::time::{interval, Duration};

// 连接管理器结构体
struct ConnectionManager {
    clients: Arc<RwLock<Vec<RpcClient>>>,
    maintenance_interval: Duration,
}

impl ConnectionManager {
    fn new(clients: Arc<RwLock<Vec<RpcClient>>>) -> Self {
        Self {
            clients,
            maintenance_interval: Duration::from_secs(60), // 每分钟检查一次
        }
    }

    async fn start_maintenance(&self) {
        info!("Starting WebSocket connection maintenance...");
        
        let mut interval_timer = interval(self.maintenance_interval);
        
        loop {
            interval_timer.tick().await;
            self.perform_maintenance().await;
        }
    }

    async fn perform_maintenance(&self) {
        debug!("Performing WebSocket connection maintenance...");
        
        let mut clients = self.clients.write().await;
        
        for client in clients.iter_mut() {
            if client.is_websocket {
                // 维护 WebSocket 连接
                client.maintain_connection().await;
                
                // 检查连接健康状态
                let is_healthy = client.check_connection_health().await;
                if !is_healthy {
                    warn!("WebSocket connection to {} is unhealthy, will reconnect on next request", client.get_name());
                }
                
                // 获取连接信息用于日志
                if let Some((healthy, last_used)) = client.get_connection_info().await {
                    debug!("Node {}: healthy={}, last_used={:?}", client.get_name(), healthy, last_used);
                }
            }
        }
    }

    async fn get_connection_stats(&self) -> Vec<(String, bool, Option<std::time::Duration>)> {
        let clients = self.clients.read().await;
        let mut stats = Vec::new();
        
        for client in clients.iter() {
            if client.is_websocket {
                let is_healthy = client.check_connection_health().await;
                let last_used = client.get_connection_info().await.map(|(_, duration)| duration);
                stats.push((client.get_name().to_string(), is_healthy, last_used));
            }
        }
        
        stats
    }

    async fn force_reconnect_all(&self) {
        info!("Forcing reconnection of all WebSocket connections...");
        
        let mut clients = self.clients.write().await;
        
        for client in clients.iter_mut() {
            if client.is_websocket {
                // 标记所有连接为不健康，强制下次请求时重新连接
                let mut conn_guard = client.websocket_connection.write().await;
                if let Some(conn) = conn_guard.as_mut() {
                    conn.is_healthy = false;
                    debug!("Marked connection to {} as unhealthy for forced reconnection", client.get_name());
                }
            }
        }
    }

    async fn pre_connect_all_wss(&self) {
        info!("Starting pre-connection of all WSS nodes...");
        
        let mut clients = self.clients.write().await;
        
        for client in clients.iter_mut() {
            if client.is_websocket {
                info!("Pre-connecting to WSS node: {}", client.get_name());
                match client.pre_connect_websocket().await {
                    Ok(_) => info!("✅ Successfully pre-connected to {}", client.get_name()),
                    Err(e) => warn!("❌ Failed to pre-connect to {}: {}", client.get_name(), e),
                }
            }
        }
        
        info!("WSS pre-connection completed");
    }
}

pub struct LoadBalancer {
    clients: Arc<RwLock<Vec<RpcClient>>>,
    current_index: Arc<RwLock<usize>>,
    strategy: LoadBalancingStrategy,
    connection_manager: Arc<ConnectionManager>,
}

impl LoadBalancer {
    pub async fn new(nodes: Vec<RpcNode>) -> Result<Self> {
        let mut clients = Vec::new();
        
        for node in nodes {
            if node.enabled {
                let client = RpcClient::new(
                    node.url.clone(),
                    node.name.clone(),
                    node.max_requests_per_second,
                );
                clients.push(client);
                info!("Initialized RPC client for node: {}", node.name);
            }
        }

        if clients.is_empty() {
            return Err(anyhow::anyhow!("No enabled RPC nodes found"));
        }

        let clients_arc = Arc::new(RwLock::new(clients));
        let connection_manager = Arc::new(ConnectionManager::new(Arc::clone(&clients_arc)));
        
        Ok(Self {
            clients: clients_arc,
            current_index: Arc::new(RwLock::new(0)),
            strategy: LoadBalancingStrategy::RoundRobin,
            connection_manager,
        })
    }

    pub async fn send_request(&self, method: &str, params: Option<Value>) -> Result<RpcResponse> {
        let mut attempts = 0;
        let max_attempts = self.clients.read().await.len();

        info!("🚀 Processing RPC request: {} (attempt {}/{})", method, attempts + 1, max_attempts);

        while attempts < max_attempts {
            let client = self.select_client().await;
            if let Some(mut client) = client {
                info!("🎯 Attempting request via node: {} (attempt {}/{})", client.get_name(), attempts + 1, max_attempts);
                
                match client.send_request(method, params.clone()).await {
                    Ok(response) => {
                        if response.success {
                            info!("✅ Request completed successfully via {}", client.get_name());
                            return Ok(response);
                        } else {
                            warn!("⚠️ Request failed via {}: {:?}", client.get_name(), response.error);
                            // 继续尝试下一个节点
                        }
                    }
                    Err(e) => {
                        warn!("⚠️ Request error via {}: {}", client.get_name(), e);
                        // 继续尝试下一个节点
                    }
                }
            }
            attempts += 1;
        }

        error!("❌ All RPC nodes failed after {} attempts", max_attempts);
        Err(anyhow::anyhow!("All RPC nodes failed after {} attempts", max_attempts))
    }

    async fn select_client(&self) -> Option<RpcClient> {
        let clients = self.clients.read().await;
        if clients.is_empty() {
            return None;
        }

        match self.strategy {
            LoadBalancingStrategy::RoundRobin => {
                let mut index = self.current_index.write().await;
                let client = clients[*index].clone();
                *index = (*index + 1) % clients.len();
                Some(client)
            }
            LoadBalancingStrategy::WeightedRoundRobin => {
                // 简单的权重轮询实现
                let mut index = self.current_index.write().await;
                let client = clients[*index].clone();
                *index = (*index + 1) % clients.len();
                Some(client)
            }
            LoadBalancingStrategy::LeastConnections => {
                // 选择连接数最少的节点
                let mut selected_index = 0;
                
                for (i, client) in clients.iter().enumerate() {
                    if client.is_healthy() {
                        // 这里可以添加更复杂的连接数统计
                        if i < selected_index {
                            selected_index = i;
                        }
                    }
                }
                
                Some(clients[selected_index].clone())
            }
        }
    }

    pub async fn get_healthy_nodes(&self) -> Vec<String> {
        let clients = self.clients.read().await;
        clients.iter()
            .filter(|client| client.is_healthy())
            .map(|client| client.get_name().to_string())
            .collect()
    }

    pub async fn get_node_status(&self) -> Vec<(String, bool)> {
        let clients = self.clients.read().await;
        clients.iter()
            .map(|client| (client.get_name().to_string(), client.is_healthy()))
            .collect()
    }

    pub fn node_count(&self) -> usize {
        // 注意：这里需要处理异步访问
        // 在实际使用中，应该使用异步方法
        0 // 临时返回值
    }

    pub async fn node_count_async(&self) -> usize {
        let clients = self.clients.read().await;
        clients.len()
    }

    pub async fn start_connection_maintenance(&self) {
        let manager: Arc<ConnectionManager> = Arc::clone(&self.connection_manager);
        tokio::spawn(async move {
            manager.start_maintenance().await;
        });
    }

    pub async fn pre_connect_all_wss(&self) {
        let manager: Arc<ConnectionManager> = Arc::clone(&self.connection_manager);
        tokio::spawn(async move {
            manager.pre_connect_all_wss().await;
        });
    }

    pub async fn get_connection_stats(&self) -> Vec<(String, bool, Option<std::time::Duration>)> {
        self.connection_manager.get_connection_stats().await
    }

    pub async fn force_reconnect_all(&self) {
        self.connection_manager.force_reconnect_all().await;
    }
}
