use rpc_load_balancer::config::Config;
use rpc_load_balancer::load_balancer::LoadBalancer;

#[tokio::test]
async fn test_load_balancer_creation() {
    let config = Config::default();
    let lb = LoadBalancer::new(config.rpc_nodes).await;
    assert!(lb.is_ok());
    
    let lb = lb.unwrap();
    let node_count = lb.node_count_async().await;
    assert_eq!(node_count, 3); // 默认配置有3个节点
}

#[tokio::test]
async fn test_node_status() {
    let config = Config::default();
    let lb = LoadBalancer::new(config.rpc_nodes).await.unwrap();
    
    let status = lb.get_node_status().await;
    assert!(!status.is_empty());
    
    // 所有节点应该都是健康的
    for (_, healthy) in status {
        assert!(healthy);
    }
}
