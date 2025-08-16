# 环境变量配置说明

## 概述

RPC Load Balancer 支持通过环境变量进行配置，这使得部署和管理更加灵活。您可以通过创建 `.env` 文件或设置系统环境变量来配置服务。

## 快速开始

### 1. 创建配置文件

```bash
# 复制配置模板（如果存在）
cp .env.example .env

# 或者直接创建 .env 文件
touch .env
```

### 2. 配置节点

编辑 `.env` 文件，添加您的BSC节点配置：

```bash
# WebSocket服务器配置
WEBSOCKET_PORT=8080
LOAD_BALANCING_STRATEGY=RoundRobin
HEALTH_CHECK_INTERVAL=30
REQUEST_TIMEOUT=10

# BSC WSS节点（推荐 - 低延迟）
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

# HTTP节点（备用）
BSC_NODE_3_URL=https://your-bsc-node-1.com
BSC_NODE_3_NAME=BSC-Node-1
BSC_NODE_3_WEIGHT=1
BSC_NODE_3_MAX_REQUESTS_PER_SECOND=100
BSC_NODE_3_ENABLED=true
```

## 配置参数详解

### 服务器配置

| 参数 | 默认值 | 说明 |
|------|--------|------|
| `WEBSOCKET_PORT` | 8080 | WebSocket服务器监听端口 |
| `LOAD_BALANCING_STRATEGY` | RoundRobin | 负载均衡策略 |
| `HEALTH_CHECK_INTERVAL` | 30 | 健康检查间隔（秒） |
| `REQUEST_TIMEOUT` | 10 | 请求超时时间（秒） |

### 节点配置

每个节点需要以下配置项：

| 参数 | 说明 | 示例 |
|------|------|------|
| `BSC_NODE_X_URL` | 节点URL（支持wss://和https://） | `wss://node.com` |
| `BSC_NODE_X_NAME` | 节点名称 | `BSC-Node-1` |
| `BSC_NODE_X_WEIGHT` | 权重（用于加权轮询） | `2` |
| `BSC_NODE_X_MAX_REQUESTS_PER_SECOND` | 每秒最大请求数 | `100` |
| `BSC_NODE_X_ENABLED` | 是否启用 | `true` |

**注意**: 将 `X` 替换为节点编号（1, 2, 3...）

## 负载均衡策略

### RoundRobin（轮询）
- 按顺序依次选择节点
- 适合节点性能相近的情况

### WeightedRoundRobin（加权轮询）
- 根据权重选择节点
- 权重高的节点被选中的概率更高

### LeastConnections（最少连接数）
- 选择当前连接数最少的节点
- 适合负载不均匀的情况

## 协议选择

系统会自动检测节点URL并选择合适的协议：

- **WSS节点** (`wss://`): 低延迟，适合高频请求
- **HTTP节点** (`https://`): 兼容性好，适合备用

## 环境变量优先级

1. `.env` 文件
2. 系统环境变量
3. 默认配置

## 部署建议

### 生产环境
```bash
# 使用WSS节点作为主要节点
BSC_NODE_1_URL=wss://your-wss-node.com
BSC_NODE_1_WEIGHT=3
BSC_NODE_1_ENABLED=true

# HTTP节点作为备用
BSC_NODE_2_URL=https://backup-node.com
BSC_NODE_2_WEIGHT=1
BSC_NODE_2_ENABLED=true
```

### 开发环境
```bash
# 使用公共测试节点
BSC_NODE_1_URL=https://bsc-testnet.publicnode.com
BSC_NODE_1_NAME=BSC-TestNet
BSC_NODE_1_WEIGHT=1
BSC_NODE_1_ENABLED=true
```

## 故障排除

### 常见问题

1. **节点连接失败**
   - 检查URL格式是否正确
   - 验证网络连接
   - 确认节点服务状态

2. **配置不生效**
   - 确保 `.env` 文件在项目根目录
   - 重启服务
   - 检查环境变量名称拼写

3. **性能问题**
   - 调整节点权重
   - 优化请求限制
   - 监控节点响应时间

### 调试模式

```bash
# 设置详细日志
export RUST_LOG=debug

# 启动服务
cargo run
```

## 安全注意事项

- 不要将包含敏感信息的 `.env` 文件提交到版本控制
- 生产环境使用强密码和API密钥
- 定期轮换节点访问凭证
- 监控异常访问模式
