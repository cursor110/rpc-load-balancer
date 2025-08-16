#!/bin/bash

# RPC Load Balancer 启动脚本

echo "🚀 启动 RPC Load Balancer..."

# 检查.env文件
if [ ! -f ".env" ]; then
    echo "⚠️  未找到 .env 文件，将使用默认配置"
    echo "💡 建议创建 .env 文件以自定义配置"
    echo "📖 查看 ENV_CONFIG.md 了解配置方法"
    echo ""
else
    echo "✅ 找到 .env 配置文件"
fi

# 设置日志级别
export RUST_LOG=${RUST_LOG:-info}

# 检查是否已经编译
if [ ! -f "target/release/rpc-load-balancer" ]; then
    echo "📦 编译项目..."
    cargo build --release
fi

# 启动服务
echo "🌐 启动 WebSocket 服务器..."
echo "📊 监控日志输出..."
echo "🛑 按 Ctrl+C 停止服务"
echo ""

./target/release/rpc-load-balancer
