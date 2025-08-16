use futures::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use url::Url;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 连接到WebSocket服务器
    let url = "ws://127.0.0.1:8080";
    let (ws_stream, _) = connect_async(Url::parse(url)?).await?;
    println!("Connected to WebSocket server at {}", url);

    let (mut write, mut read) = ws_stream.split();

    // 发送测试请求
    let test_requests = vec![
        json!({
            "method": "get_node_status"
        }),
        json!({
            "method": "eth_blockNumber",
            "params": []
        }),
        json!({
            "method": "eth_getBalance",
            "params": ["0x742d35Cc6634C0532925a3b8D4C9db96C4b4d8b6", "latest"]
        }),
    ];

    for request in test_requests {
        println!("\nSending request: {}", request);
        
        // 发送请求
        let msg = Message::Text(request.to_string());
        write.send(msg).await?;

        // 等待响应
        if let Some(msg) = read.next().await {
            match msg? {
                Message::Text(text) => {
                    println!("Received response: {}", text);
                }
                Message::Close(_) => {
                    println!("Connection closed");
                    break;
                }
                _ => {}
            }
        }

        // 等待一下再发送下一个请求
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;
    }

    // 关闭连接
    write.send(Message::Close(None)).await?;
    println!("\nTest completed successfully!");

    Ok(())
}
