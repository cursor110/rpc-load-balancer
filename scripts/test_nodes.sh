#!/bin/bash

# RPC Load Balancer 节点连接测试脚本

echo "🔍 测试 RPC 节点连接..."
echo ""

# 加载环境变量
if [ -f ".env" ]; then
    export $(cat .env | grep -v '^#' | xargs)
    echo "✅ 已加载 .env 配置"
else
    echo "❌ 未找到 .env 文件"
    exit 1
fi

# 测试函数
test_node() {
    local node_num=$1
    local url_key="BSC_NODE_${node_num}_URL"
    local name_key="BSC_NODE_${node_num}_NAME"
    
    if [ -z "${!url_key}" ]; then
        return
    fi
    
    local url="${!url_key}"
    local name="${!name_key}"
    
    echo "🧪 测试节点 $node_num: $name"
    echo "   URL: $url"
    
    # 检查URL格式
    if [[ $url == wss://* ]]; then
        echo "   🌐 协议: WSS"
        echo "   ⚠️  WSS 节点需要特殊测试，跳过简单连接测试"
    elif [[ $url == https://* ]]; then
        echo "   🔗 协议: HTTP"
        
        # 测试HTTP连接
        if curl -s --connect-timeout 10 --max-time 30 "$url" > /dev/null 2>&1; then
            echo "   ✅ HTTP 连接成功"
        else
            echo "   ❌ HTTP 连接失败"
        fi
        
        # 测试RPC方法
        rpc_response=$(curl -s --connect-timeout 10 --max-time 30 \
            -H "Content-Type: application/json" \
            -d '{"jsonrpc":"2.0","method":"eth_blockNumber","params":[],"id":1}' \
            "$url" 2>/dev/null)
        
        if [ $? -eq 0 ] && [ -n "$rpc_response" ]; then
            echo "   ✅ RPC 调用成功"
            echo "   📊 响应: $(echo $rpc_response | cut -c1-100)..."
        else
            echo "   ❌ RPC 调用失败"
        fi
    else
        echo "   ⚠️  未知协议"
    fi
    
    echo ""
}

# 测试所有配置的节点
for i in {1..10}; do
    test_node $i
done

echo "🔧 节点测试完成"
echo ""
echo "💡 提示:"
echo "   - WSS 节点需要 WebSocket 客户端测试"
echo "   - 检查网络连接和防火墙设置"
echo "   - 验证节点服务是否正常运行"
echo "   - 某些节点可能需要 API 密钥或认证"
