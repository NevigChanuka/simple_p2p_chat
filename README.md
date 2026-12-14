# Simple P2P Chat

A simple peer-to-peer (P2P) terminal chat application built with **Rust**, **Iroh**, and **Tokio**. It allows two peers to communicate directly through an encrypted QUIC connection without requiring a centralized chat server.

## Features

- **Peer-to-Peer Communication:** Establish direct connections between two peers without a traditional central chat server.
- **QUIC Transport:** Uses QUIC for reliable and secure communication.
- **Peer Discovery:** Uses Iroh's `discovery_n0()` for peer discovery.
- **Bidirectional Streaming:** Send and receive messages simultaneously over a single bidirectional stream.
- **Asynchronous I/O:** Powered by Tokio for non-blocking communication.
- **Interactive Terminal Interface:** Choose whether to create or join a chat.
- **Encrypted Communication:** Uses Iroh's secure connection infrastructure.

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Systems programming language |
| Iroh | P2P networking and peer connectivity |
| Tokio | Asynchronous runtime |
| QUIC | Secure and reliable transport protocol |
| Anyhow | Error handling |

## Prerequisites

Make sure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install)
- [Cargo](https://doc.rust-lang.org/cargo/)

Check your installation:

```bash
rustc --version
cargo --version
```

## Installation

Clone the repository:

```bash
git clone https://github.com/YOUR_USERNAME/rust-p2p-chat.git
```

Navigate to the project directory:

```bash
cd rust-p2p-chat
```

Build the project:

```bash
cargo build
```

## Usage

Run the application:

```bash
cargo run
```

The application displays an interactive menu:

```text
1. Create a chat
2. Join a chat
Choose an option (1 or 2):
```

### 1. Create a Chat (Peer A)

Select option `1` to create a chat.

```text
1. Create a chat
2. Join a chat
Choose an option (1 or 2):
1

My ID: YOUR_IROH_NODE_ID
Waiting for peer to join...
```

Your Iroh Node ID will be displayed.

Share this Node ID with the other peer so they can connect to you.

The application will wait for an incoming connection.

### 2. Join a Chat (Peer B)

Select option `2` on the second device.

```text
1. Create a chat
2. Join a chat
Choose an option (1 or 2):
2

Enter peer ID:
```

Enter the Node ID shared by Peer A.

```text
Enter peer ID:
YOUR_IROH_NODE_ID

Connecting to YOUR_IROH_NODE_ID...
```

The application will attempt to establish a connection with Peer A.

### 3. Start Chatting

Once the connection is established, both peers can send and receive messages simultaneously.

```text
Connected! Type a message and press Enter (Ctrl+C to quit).

Hello!
Peer: Hi there!
How are you?
Peer: I'm doing great!
```

Press `Ctrl+C` to exit the application.

## How It Works

The application uses Iroh to establish peer-to-peer connections through QUIC.

### Connection Architecture

```text
          Peer A                         Peer B
       (Chat Creator)                  (Chat Joiner)
             |                              |
             |                              |
       Create Endpoint               Create Endpoint
             |                              |
       Display Node ID                      |
             |                              |
             |<--------- Node ID -----------|
             |                              |
             |                         Connect to A
             |                              |
             |<====== QUIC Connection =====>|
             |                              |
       Accept Connection              Open Connection
             |                              |
             |<==== Bidirectional Stream ==>|
             |                              |
             |<====== Chat Messages =======>|
             |                              |
```

### Communication Flow

1. **Endpoint Creation:** Both peers create an Iroh endpoint.
2. **Protocol Configuration:** Both endpoints register the `chat/1` ALPN protocol.
3. **Peer Discovery:** Iroh uses `discovery_n0()` to support peer discovery.
4. **Node ID Exchange:** Peer A shares its Node ID with Peer B.
5. **Connection Establishment:** Peer B connects to Peer A using the Node ID.
6. **Incoming Connection:** Peer A accepts the incoming connection.
7. **Bidirectional Stream:** Both peers establish a bidirectional QUIC stream.
8. **Message Exchange:** Tokio handles asynchronous reading and writing of chat messages.

## Technical Implementation

### Endpoint Configuration

```rust
let endpoint = Endpoint::builder()
    .alpns(vec![b"chat/1".to_vec()])
    .discovery_n0()
    .bind()
    .await?;
```

Each peer creates an endpoint with:

- A unique Iroh Node ID.
- The `chat/1` application protocol.
- Iroh's N0 discovery service.

### Bidirectional Communication

The application uses QUIC bidirectional streams.

**Peer A (Accepting a stream):**

```rust
let incoming = endpoint.accept().await.expect("endpoint closed");
let conn = incoming.await?;
let (send, recv) = conn.accept_bi().await?;
```

**Peer B (Opening a stream):**

```rust
let conn = endpoint.connect(peer_id, b"chat/1").await?;
let (send, recv) = conn.open_bi().await?;
```

Both peers can now send and receive messages through the same connection.

## Project Structure

```text
rust-p2p-chat/
│
├── src/
│   └── main.rs
│
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## Dependencies

Add the following dependencies to your `Cargo.toml`:

```toml
[dependencies]
anyhow = "1"
iroh = "0.95"
tokio = { version = "1", features = ["full"] }
```

**Note:** Ensure your Iroh dependency version matches the API used in your source code.

## Learning Objectives

This project explores fundamental concepts of peer-to-peer networking and asynchronous programming:

- Understanding P2P networking architecture.
- Working with Iroh Node IDs.
- Understanding peer discovery.
- Establishing encrypted QUIC connections.
- Implementing bidirectional communication streams.
- Handling asynchronous I/O with Tokio.
- Building network applications using Rust.
