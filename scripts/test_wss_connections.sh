#!/bin/bash

# WSS 连接池测试脚本

echo "🧪 测试 WSS 连接池功能..."
echo ""

# 检查服务是否运行
if ! pgrep -f "rpc-load-balancer" > /dev/null; then
    echo "❌ RPC Load Balancer 服务未运行"
    echo "💡 请先启动服务: ./scripts/start.sh"
    exit 1
fi

echo "✅ 服务正在运行"
echo ""

# 测试连接状态查询
echo "📊 测试连接状态查询..."
echo "发送: get_connection_stats"
response=$(echo '{"method":"get_connection_stats"}' | websocat ws://127.0.0.1:8080 2>/dev/null || echo '{"error":"Connection failed"}')

if echo "$response" | grep -q "success.*true"; then
    echo "✅ 连接状态查询成功"
    echo "📋 响应: $response"
else
    echo "❌ 连接状态查询失败: $response"
fi

echo ""

# 测试多次请求以验证连接复用
echo "🔄 测试连接复用（发送多个请求）..."
for i in {1..5}; do
    echo "请求 $i: eth_blockNumber"
    response=$(echo '{"method":"eth_blockNumber","params":[]}' | websocat ws://127.0.0.1:8080 2>/dev/null || echo '{"error":"Connection failed"}')
    
    if echo "$response" | grep -q "success.*true"; then
        echo "  ✅ 成功"
    else
        echo "  ❌ 失败: $response"
    fi
    
    sleep 1
done

echo ""

# 测试强制重连
echo "🔄 测试强制重连..."
response=$(echo '{"method":"force_reconnect"}' | websocat ws://127.0.0.1:8080 2>/dev/null || echo '{"error":"Connection failed"}')

if echo "$response" | grep -q "success.*true"; then
    echo "✅ 强制重连成功"
else
    echo "❌ 强制重连失败: $response"
fi

echo ""

# 再次测试连接状态
echo "📊 重连后的连接状态..."
response=$(echo '{"method":"get_connection_stats"}' | websocat ws://127.0.0.1:8080 2>/dev/null || echo '{"error":"Connection failed"}')

if echo "$response" | grep -q "success.*true"; then
    echo "✅ 连接状态查询成功"
    echo "📋 响应: $response"
else
    echo "❌ 连接状态查询失败: $response"
fi

echo ""
echo "🔧 WSS 连接池测试完成"
echo ""
echo "💡 提示:"
echo "   - 如果看到连接复用，说明连接池工作正常"
echo "   - 如果连接失败，请检查节点配置和网络连接"
echo "   - 查看服务日志了解详细连接信息"
