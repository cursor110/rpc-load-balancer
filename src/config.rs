use serde::{Deserialize, Serialize};
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcNode {
    pub url: String,
    pub name: String,
    pub weight: u32,
    pub max_requests_per_second: Option<u32>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub websocket_port: u16,
    pub rpc_nodes: Vec<RpcNode>,
    pub load_balancing_strategy: LoadBalancingStrategy,
    pub health_check_interval: u64,
    pub request_timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoadBalancingStrategy {
    RoundRobin,
    WeightedRoundRobin,
    LeastConnections,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            websocket_port: 8080,
            rpc_nodes: vec![
                RpcNode {
                    url: "https://bsc-dataseed1.binance.org".to_string(),
                    name: "BSC-Node-1".to_string(),
                    weight: 1,
                    max_requests_per_second: Some(100),
                    enabled: true,
                },
                RpcNode {
                    url: "https://bsc-dataseed2.binance.org".to_string(),
                    name: "BSC-Node-2".to_string(),
                    weight: 1,
                    max_requests_per_second: Some(100),
                    enabled: true,
                },
                RpcNode {
                    url: "https://bsc-dataseed3.binance.org".to_string(),
                    name: "BSC-Node-3".to_string(),
                    weight: 1,
                    max_requests_per_second: Some(100),
                    enabled: true,
                },
            ],
            load_balancing_strategy: LoadBalancingStrategy::RoundRobin,
            health_check_interval: 30,
            request_timeout: 10,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        // 这里可以从环境变量或配置文件加载
        // 目前使用默认配置
        Ok(Self::default())
    }
}
