#!/bin/bash

# WSS 预连接测试脚本

echo "🧪 测试 WSS 预连接功能..."
echo ""

# 检查服务是否运行
if ! pgrep -f "rpc-load-balancer" > /dev/null; then
    echo "❌ RPC Load Balancer 服务未运行"
    echo "💡 请先启动服务: ./scripts/start.sh"
    exit 1
fi

echo "✅ 服务正在运行"
echo ""

# 等待预连接完成
echo "⏳ 等待 WSS 预连接完成..."
sleep 5

# 检查连接状态
echo "📊 检查 WSS 连接状态..."
response=$(echo '{"method":"get_connection_stats"}' | websocat ws://127.0.0.1:8080 2>/dev/null || echo '{"error":"Connection failed"}')

if echo "$response" | grep -q "success.*true"; then
    echo "✅ 连接状态查询成功"
    echo "📋 响应: $response"
else
    echo "❌ 连接状态查询失败: $response"
fi

echo ""

# 测试快速请求（应该使用预连接）
echo "🚀 测试快速请求（使用预连接）..."
start_time=$(date +%s%N)

for i in {1..3}; do
    echo "请求 $i: eth_blockNumber"
    response=$(echo '{"method":"eth_blockNumber","params":[]}' | websocat ws://127.0.0.1:8080 2>/dev/null || echo '{"error":"Connection failed"}')
    
    if echo "$response" | grep -q "success.*true"; then
        echo "  ✅ 成功"
    else
        echo "  ❌ 失败: $response"
    fi
    
    # 快速连续请求，验证预连接效果
    sleep 0.1
done

end_time=$(date +%s%N)
total_time=$(( (end_time - start_time) / 1000000 ))

echo ""
echo "⏱️  总耗时: ${total_time}ms"
echo "📊 平均每个请求: $((total_time / 3))ms"

echo ""
echo "🔍 查看服务日志了解预连接详情:"
echo "   tail -f /tmp/rpc-load-balancer.log  # 如果配置了日志文件"
echo "   或者查看控制台输出"

echo ""
echo "🔧 WSS 预连接测试完成"
echo ""
echo "💡 预期结果:"
echo "   - 首次请求可能较慢（建立连接）"
echo "   - 后续请求应该很快（使用预连接）"
echo "   - 日志中应该看到预连接信息"
echo "   - 响应时间应该显著降低"
