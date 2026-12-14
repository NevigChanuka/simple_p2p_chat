# Rust P2P Chat

A simple peer-to-peer (P2P) terminal chat application built with **Rust**, **Iroh**, and **Tokio**. It enables two peers to communicate directly over an encrypted QUIC connection without requiring a centralized chat server.

## Features

- **Peer-to-Peer Communication:** Establish direct connections between two peers.
- **QUIC Transport:** Uses QUIC for reliable, low-latency communication.
- **Node Discovery:** Uses Iroh's `discovery_n0()` for peer discovery.
- **Bidirectional Streaming:** Send and receive messages simultaneously.
- **Asynchronous I/O:** Powered by Tokio for non-blocking communication.
- **Terminal Interface:** Simple command-line messaging interface.
- **Encrypted Communication:** Uses Iroh's secure connection infrastructure.

## Tech Stack

| Technology | Purpose                             |
| ---------- | ----------------------------------- |
| Rust       | Programming language                |
| Iroh       | P2P networking and peer connections |
| Tokio      | Asynchronous runtime                |
| QUIC       | Secure transport protocol           |
| Anyhow     | Error handling                      |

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

The application supports two connection modes:

### 1. Start the First Peer (Receiver)

Run the application without any arguments:

```bash
cargo run
```

The application will generate and display your Iroh Node ID.

Example:

```text
My ID: <YOUR_NODE_ID>
Waiting for peer to join...
```

Share your Node ID with the other peer.

### 2. Connect the Second Peer (Sender)

Run the application with the first peer's Node ID:

```bash
cargo run -- <PEER_NODE_ID>
```

Example:

```bash
cargo run -- 12D3KooWExamplePeerNodeID
```

The application will attempt to establish a connection with the specified peer.

### 3. Start Chatting

Once the connection is established, both peers can send and receive messages simultaneously.

Example:

```text
Connected! Type a message and press Enter (Ctrl+C to quit).

Hello!
Peer: Hi there!
How are you?
Peer: I'm doing great!
```

Press `Ctrl+C` to exit.

## How It Works

The application uses Iroh to establish a peer-to-peer connection.

### Connection Architecture

```text
       Peer A                         Peer B
   (Receiver Mode)                (Sender Mode)
        |                               |
        |                               |
        |       Node Discovery          |
        |<----------------------------->|
        |                               |
        |       QUIC Connection         |
        |<=============================>|
        |                               |
        |       Bidirectional Stream     |
        |<=============================>|
        |                               |
        |       Chat Messages           |
        |<----------------------------->|
        |                               |
```

### Communication Flow

1. **Endpoint Creation:** Each peer creates an Iroh endpoint.
2. **Node Discovery:** Iroh uses `discovery_n0()` to discover peers.
3. **Connection Establishment:** The initiating peer connects using the receiver's Node ID.
4. **Stream Creation:** A bidirectional QUIC stream is established.
5. **Message Exchange:** Both peers can send and receive text messages simultaneously.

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

*Note: Use dependency versions compatible with your installed Iroh API.*

## Learning Objectives

This project explores fundamental concepts of peer-to-peer networking and asynchronous programming:

- Understanding P2P networking architecture.
- Working with Node IDs and peer discovery.
- Establishing QUIC connections.
- Using bidirectional streams.
- Handling asynchronous TCP-like communication patterns.
- Building network applications with Rust and Tokio.

