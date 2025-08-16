#!/bin/bash

# RPC Load Balancer 配置验证脚本

echo "🔍 验证 RPC Load Balancer 配置..."
echo ""

# 检查.env文件
if [ -f ".env" ]; then
    echo "✅ 找到 .env 文件"
    
    # 检查必要的配置项
    echo ""
    echo "📋 配置检查结果："
    
    # 检查服务器配置
    if grep -q "WEBSOCKET_PORT" .env; then
        echo "✅ WEBSOCKET_PORT 已配置"
    else
        echo "⚠️  WEBSOCKET_PORT 未配置，将使用默认值 8080"
    fi
    
    if grep -q "LOAD_BALANCING_STRATEGY" .env; then
        echo "✅ LOAD_BALANCING_STRATEGY 已配置"
    else
        echo "⚠️  LOAD_BALANCING_STRATEGY 未配置，将使用默认值 RoundRobin"
    fi
    
    # 检查节点配置
    node_count=0
    for i in {1..10}; do
        if grep -q "BSC_NODE_${i}_URL" .env; then
            node_count=$((node_count + 1))
            echo "✅ BSC_NODE_${i} 已配置"
            
            # 检查节点协议
            url=$(grep "BSC_NODE_${i}_URL" .env | cut -d'=' -f2)
            if [[ $url == wss://* ]]; then
                echo "   🌐 协议: WSS (低延迟)"
            elif [[ $url == https://* ]]; then
                echo "   🔗 协议: HTTP (兼容性)"
            else
                echo "   ⚠️  协议: 未知"
            fi
        fi
    done
    
    echo ""
    echo "📊 总计配置节点数: $node_count"
    
    if [ $node_count -eq 0 ]; then
        echo "❌ 未找到任何节点配置"
        echo "💡 请检查 .env 文件格式"
    fi
    
else
    echo "❌ 未找到 .env 文件"
    echo "💡 建议创建 .env 文件以自定义配置"
    echo "📖 查看 ENV_CONFIG.md 了解配置方法"
fi

echo ""
echo "🔧 配置验证完成"
