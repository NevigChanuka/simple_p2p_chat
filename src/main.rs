use anyhow::Result;
use iroh::{ Endpoint, NodeId };
use std::env;
use tokio::io::{ AsyncBufReadExt, AsyncWriteExt, BufReader };

#[tokio::main]
async fn main() -> Result<()> {
    let endpoint = Endpoint::builder().alpns(vec![b"chat/1".to_vec()]).discovery_n0().bind().await?;

    // Connect if a peer NodeId is provided, otherwise wait for an incoming connection
    let (mut send, mut recv) = if let Some(peer_id_str) = env::args().nth(1) {
        let peer_id: NodeId = peer_id_str.parse()?;
        println!("Connecting to {peer_id}...");
        let conn = endpoint.connect(peer_id, b"chat/1").await?;
        conn.open_bi().await?
    } else {
        println!("My ID: {}", endpoint.node_id());
        println!("Waiting for peer to join...");
        let incoming = endpoint.accept().await.expect("endpoint closed");
        let conn = incoming.await?;
        conn.accept_bi().await?
    };

    println!("Connected! Type a message and press Enter (Ctrl+C to quit).\n");

    // Read incoming bytes from the peer and print each line
    let read_task = tokio::spawn(async move {
        let mut lines = BufReader::new(&mut recv).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            println!("Peer: {line}");
        }
        println!("\nPeer disconnected.");
    });

    // Read lines from your keyboard and send them over the stream
    let mut stdin = BufReader::new(tokio::io::stdin()).lines();
    while let Ok(Some(line)) = stdin.next_line().await {
        if line.trim().is_empty() {
            continue;
        }
        send.write_all(format!("{line}\n").as_bytes()).await?;
        send.flush().await?;
    }

    read_task.abort();
    endpoint.close().await;
    Ok(())
}
