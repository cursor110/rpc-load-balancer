# 项目结构

```
rpc-load-balancer/
├── Cargo.toml                 # 项目依赖配置
├── Cargo.lock                 # 依赖锁定文件
├── README.md                  # 项目说明文档
├── PROJECT_STRUCTURE.md       # 项目结构说明
├── config.example.toml        # 配置文件示例
├── src/                       # 源代码目录
│   ├── main.rs               # 主程序入口
│   ├── lib.rs                # 库模块声明
│   ├── config.rs             # 配置管理模块
│   ├── rpc_client.rs         # RPC客户端模块
│   ├── load_balancer.rs      # 负载均衡器模块
│   └── websocket_server.rs   # WebSocket服务器模块
├── tests/                     # 测试目录
│   └── integration_test.rs   # 集成测试
├── examples/                  # 示例代码
│   └── test_client.rs        # 测试客户端示例
├── scripts/                   # 脚本目录
│   ├── start.sh              # 服务启动脚本
│   └── test_client.sh        # 测试客户端启动脚本
└── target/                    # 编译输出目录
```

## 模块说明

### 核心模块

- **`main.rs`**: 程序入口点，初始化日志、配置和启动服务
- **`config.rs`**: 配置管理，包括RPC节点配置和服务器设置
- **`rpc_client.rs`**: RPC客户端实现，处理与BSC节点的HTTP通信
- **`load_balancer.rs`**: 负载均衡器核心逻辑，实现多种负载均衡策略
- **`websocket_server.rs`**: WebSocket服务器，处理客户端连接和消息

### 配置模块

配置模块支持以下功能：
- RPC节点管理（URL、名称、权重、请求限制）
- 负载均衡策略选择
- 健康检查间隔设置
- 请求超时配置

### 负载均衡策略

1. **RoundRobin**: 简单轮询
2. **WeightedRoundRobin**: 加权轮询
3. **LeastConnections**: 最少连接数

### 健康监控

- 自动监控节点状态
- 请求限制管理
- 故障节点自动切换
- 响应时间统计

## 扩展点

### 添加新的负载均衡策略

在 `load_balancer.rs` 中：
1. 在 `LoadBalancingStrategy` 枚举中添加新策略
2. 在 `select_client` 方法中实现策略逻辑

### 支持新的区块链

在 `config.rs` 中：
1. 修改默认配置中的节点URL
2. 调整请求限制参数
3. 添加新的RPC方法支持

### 添加新的监控指标

在 `rpc_client.rs` 中：
1. 扩展 `RpcResponse` 结构体
2. 添加新的统计字段
3. 实现相应的计算方法
