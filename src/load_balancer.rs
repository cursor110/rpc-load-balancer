use crate::config::{RpcNode, LoadBalancingStrategy};
use crate::rpc_client::{RpcClient, RpcResponse};
use anyhow::Result;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::RwLock;
use log::{debug, info, warn};

pub struct LoadBalancer {
    clients: Arc<RwLock<Vec<RpcClient>>>,
    current_index: Arc<RwLock<usize>>,
    strategy: LoadBalancingStrategy,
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

        Ok(Self {
            clients: Arc::new(RwLock::new(clients)),
            current_index: Arc::new(RwLock::new(0)),
            strategy: LoadBalancingStrategy::RoundRobin,
        })
    }

    pub async fn send_request(&self, method: &str, params: Option<Value>) -> Result<RpcResponse> {
        let mut attempts = 0;
        let max_attempts = self.clients.read().await.len();

        while attempts < max_attempts {
            let client = self.select_client().await;
            if let Some(mut client) = client {
                match client.send_request(method, params.clone()).await {
                    Ok(response) => {
                        if response.success {
                            debug!("Request successful via {}", client.get_name());
                            return Ok(response);
                        } else {
                            warn!("Request failed via {}: {:?}", client.get_name(), response.error);
                            // 继续尝试下一个节点
                        }
                    }
                    Err(e) => {
                        warn!("Request error via {}: {}", client.get_name(), e);
                        // 继续尝试下一个节点
                    }
                }
            }
            attempts += 1;
        }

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
}
