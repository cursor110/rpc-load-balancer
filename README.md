# RPC Load Balancer

一个用Rust编写的RPC负载均衡器，专门为区块链节点（如BSC）设计，提供WebSocket服务和智能负载均衡功能。

## 功能特性

- 🔄 **智能负载均衡**: 支持轮询、加权轮询和最少连接数策略
- 🌐 **WebSocket服务**: 提供实时双向通信接口
- ⚡ **双协议支持**: 同时支持WSS（低延迟）和HTTP（兼容性）
- 📊 **健康监控**: 自动监控节点状态和请求限制
- 🚀 **高性能**: 基于Tokio异步运行时，支持高并发
- 🛡️ **容错机制**: 自动故障转移和重试机制
- 📝 **详细日志**: 完整的请求日志和错误追踪
- ⚙️ **环境配置**: 支持.env文件配置，易于部署和管理

## 架构设计

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   WebSocket     │    │   Load Balancer  │    │   RPC Clients   │
│    Server       │◄──►│                  │◄──►│                 │
│                 │    │                  │    │                 │
└─────────────────┘    └──────────────────┘    └─────────────────┘
         │                       │                       │
         │                       │                       │
         ▼                       ▼                       ▼
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   Client Apps   │    │  Node Selection  │    │  BSC Nodes      │
│                 │    │  Strategy        │    │                 │
└─────────────────┘    └──────────────────┘    └─────────────────┘
                                │                       │
                                │                       │
                                ▼                       ▼
                    ┌──────────────────┐    ┌─────────────────┐
                    │  Protocol Router │    │  WSS + HTTP     │
                    │                  │    │  Mixed Nodes    │
                    └──────────────────┘    └─────────────────┘
```

## 快速开始

### 1. 安装依赖

确保您的系统已安装Rust和Cargo：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### 2. 克隆项目

```bash
git clone <your-repo-url>
cd rpc-load-balancer
```

### 3. 配置节点

#### 方法1: 环境变量配置（推荐）

创建 `.env` 文件并配置节点：

```bash
# 复制配置模板
cp .env.example .env

# 编辑配置
nano .env
```

配置示例：
```bash
# WebSocket服务器配置
WEBSOCKET_PORT=8080
LOAD_BALANCING_STRATEGY=RoundRobin

# BSC WSS节点（低延迟）
BSC_NODE_1_URL=wss://your-wss-node-1.com
BSC_NODE_1_NAME=BSC-WSS-Node-1
BSC_NODE_1_WEIGHT=2
BSC_NODE_1_MAX_REQUESTS_PER_SECOND=100
BSC_NODE_1_ENABLED=true

BSC_NODE_2_URL=wss://your-wss-node-2.com
BSC_NODE_2_NAME=BSC-WSS-Node-2
BSC_NODE_2_WEIGHT=2
BSC_NODE_2_MAX_REQUESTS_PER_SECOND=100
BSC_NODE_2_ENABLED=true
```

#### 方法2: 代码配置

编辑 `src/config.rs` 中的节点配置：

```rust
// 默认配置包含3个BSC节点
RpcNode {
    url: "https://your-bsc-node-1.com".to_string(),
    name: "BSC-Node-1".to_string(),
    weight: 1,
    max_requests_per_second: Some(100),
    enabled: true,
}
```

### 4. 编译和运行

```bash
# 编译项目
cargo build --release

# 运行服务
cargo run --release

# 或者直接运行编译后的二进制文件
./target/release/rpc-load-balancer
```

### 5. 连接WebSocket服务

服务将在 `ws://127.0.0.1:8080` 上启动。

## 使用方法

### WebSocket消息格式

#### 发送RPC请求

```json
{
    "method": "eth_blockNumber",
    "params": []
}
```

#### 获取节点状态

```json
{
    "method": "get_node_status"
}
```

#### 获取健康节点列表

```json
{
    "method": "get_healthy_nodes"
}
```

### 响应格式

#### 成功响应

```json
{
    "success": true,
    "result": "0x123456",
    "method": "eth_blockNumber"
}
```

#### 错误响应

```json
{
    "success": false,
    "error": "Rate limit exceeded",
    "method": "eth_blockNumber"
}
```

## 配置选项

### 负载均衡策略

- **RoundRobin**: 简单轮询
- **WeightedRoundRobin**: 加权轮询
- **LeastConnections**: 最少连接数

### 节点配置

- `url`: RPC节点地址（支持 `wss://` 和 `https://`）
- `name`: 节点名称
- `weight`: 权重（用于加权轮询）
- `max_requests_per_second`: 每秒最大请求数
- `enabled`: 是否启用

**协议优先级**: WSS节点通常具有更低的延迟，建议设置更高的权重

## 性能特性

- **异步处理**: 基于Tokio异步运行时
- **双协议支持**: 自动选择WSS（低延迟）或HTTP（兼容性）
- **连接池**: 复用HTTP连接，WebSocket长连接
- **超时控制**: 可配置的请求超时
- **速率限制**: 智能的请求限制管理
- **故障转移**: 自动切换到健康节点
- **协议优化**: WSS节点优先，减少网络延迟

## 监控和日志

项目使用 `log` crate 提供详细的日志记录：

```bash
# 设置日志级别
export RUST_LOG=debug

# 运行服务查看详细日志
cargo run
```

## 扩展功能

### 添加新的负载均衡策略

在 `src/load_balancer.rs` 中添加新的策略：

```rust
pub enum LoadBalancingStrategy {
    RoundRobin,
    WeightedRoundRobin,
    LeastConnections,
    // 添加新策略
    CustomStrategy,
}
```

### 支持新的区块链

修改 `src/config.rs` 中的默认配置，添加新的节点类型。

## 故障排除

### 常见问题

1. **连接被拒绝**: 检查端口是否被占用
2. **节点无响应**: 验证RPC节点地址和网络连接
3. **请求超时**: 调整 `request_timeout` 配置

### 调试模式

```bash
RUST_LOG=debug cargo run
```

## 贡献

欢迎提交Issue和Pull Request！

## 许可证

MIT License

## 相关项目

- [Chainlink Node](https://github.com/smartcontractkit/chainlink)
- [Ethereum JSON-RPC](https://github.com/ethereum/go-ethereum)
- [Tokio](https://github.com/tokio-rs/tokio)
