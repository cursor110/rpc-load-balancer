use crate::rpc_client::RpcClient;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use log::{info, warn, debug};

pub struct ConnectionManager {
    clients: Arc<RwLock<Vec<RpcClient>>>,
    maintenance_interval: Duration,
}

impl ConnectionManager {
    pub fn new(clients: Arc<RwLock<Vec<RpcClient>>>) -> Self {
        Self {
            clients,
            maintenance_interval: Duration::from_secs(60), // 每分钟检查一次
        }
    }

    pub async fn start_maintenance(&self) {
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

    pub async fn get_connection_stats(&self) -> Vec<(String, bool, Option<Duration>)> {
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

    pub async fn force_reconnect_all(&self) {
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
}
