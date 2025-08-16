#!/bin/bash

# RPC Load Balancer 启动脚本

echo "🚀 启动 RPC Load Balancer..."

# 设置日志级别
export RUST_LOG=info

# 检查是否已经编译
if [ ! -f "target/release/rpc-load-balancer" ]; then
    echo "📦 编译项目..."
    cargo build --release
fi

# 启动服务
echo "🌐 启动 WebSocket 服务器在端口 8080..."
echo "📊 监控日志输出..."
echo "🛑 按 Ctrl+C 停止服务"
echo ""

./target/release/rpc-load-balancer
