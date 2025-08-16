#!/bin/bash

# RPC Load Balancer 测试客户端启动脚本

echo "🧪 启动测试客户端..."

# 检查是否已经编译
if [ ! -f "target/release/examples/test_client" ]; then
    echo "📦 编译测试客户端..."
    cargo build --release --example test_client
fi

# 启动测试客户端
echo "🔌 连接到 WebSocket 服务器..."
echo "📡 发送测试请求..."
echo ""

./target/release/examples/test_client
