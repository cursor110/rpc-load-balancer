use serde::{Deserialize, Serialize};
use anyhow::Result;
use std::env;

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
                    url: "https://your-bsc-node-1.com".to_string(),
                    name: "BSC-Node-1".to_string(),
                    weight: 1,
                    max_requests_per_second: Some(100),
                    enabled: true,
                },
                RpcNode {
                    url: "https://your-bsc-node-2.com".to_string(),
                    name: "BSC-Node-2".to_string(),
                    weight: 1,
                    max_requests_per_second: Some(100),
                    enabled: true,
                },
                RpcNode {
                    url: "https://your-bsc-node-3.com".to_string(),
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
        // 加载.env文件
        dotenv::dotenv().ok();
        
        // 从环境变量读取配置
        let websocket_port = env::var("WEBSOCKET_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .unwrap_or(8080);

        let strategy = match env::var("LOAD_BALANCING_STRATEGY").unwrap_or_else(|_| "RoundRobin".to_string()).as_str() {
            "WeightedRoundRobin" => LoadBalancingStrategy::WeightedRoundRobin,
            "LeastConnections" => LoadBalancingStrategy::LeastConnections,
            _ => LoadBalancingStrategy::RoundRobin,
        };

        let health_check_interval = env::var("HEALTH_CHECK_INTERVAL")
            .unwrap_or_else(|_| "30".to_string())
            .parse()
            .unwrap_or(30);

        let request_timeout = env::var("REQUEST_TIMEOUT")
            .unwrap_or_else(|_| "10".to_string())
            .parse()
            .unwrap_or(10);

        // 从环境变量读取节点配置
        let mut rpc_nodes = Vec::new();
        
        // 尝试读取多个节点配置
        for i in 1..=10 {
            let url_key = format!("BSC_NODE_{}_URL", i);
            let name_key = format!("BSC_NODE_{}_NAME", i);
            let weight_key = format!("BSC_NODE_{}_WEIGHT", i);
            let max_req_key = format!("BSC_NODE_{}_MAX_REQUESTS_PER_SECOND", i);
            let enabled_key = format!("BSC_NODE_{}_ENABLED", i);

            if let (Ok(url), Ok(name)) = (env::var(&url_key), env::var(&name_key)) {
                let weight = env::var(&weight_key)
                    .unwrap_or_else(|_| "1".to_string())
                    .parse()
                    .unwrap_or(1);

                let max_requests_per_second = env::var(&max_req_key)
                    .ok()
                    .and_then(|s| s.parse().ok());

                let enabled = env::var(&enabled_key)
                    .unwrap_or_else(|_| "true".to_string())
                    .parse()
                    .unwrap_or(true);

                rpc_nodes.push(RpcNode {
                    url,
                    name,
                    weight,
                    max_requests_per_second,
                    enabled,
                });
            }
        }

        // 如果没有从环境变量读取到节点，使用默认配置
        if rpc_nodes.is_empty() {
            rpc_nodes = Self::default().rpc_nodes;
        }

        Ok(Config {
            websocket_port,
            rpc_nodes,
            load_balancing_strategy: strategy,
            health_check_interval,
            request_timeout,
        })
    }
}
