# Flash Cache ⚡

A lightning-fast, highly scalable, and fully distributed in-memory database and cache server written purely in Rust. Engineered for massive concurrency and fault tolerance.

## 🔥 Key Features

* **Auto-Scaling Cluster**: Dynamically adds or removes nodes based on real-time QPS monitoring.
* **Consistent Hashing**: Perfectly balances data across multiple shards and virtual nodes.
* **100% Durability (AOF)**: Write-Ahead Log (Append-Only File) implementation ensures zero data loss upon crashes.
* **Multi-Project Isolation**: Complete namespace isolation (`PROJECT <name>`) allowing multiple applications to share the same cluster securely.
* **Smart Eviction**: $O(1)$ TTL-first GC utilizing `BTreeSet` for zero-latency key expiration.
* **Blazing Fast**: Achieves over **23,000+ QPS** (tested with 50 concurrent connections).
* **Native Node.js SDK**: Built-in `napi-rs` driver for ultra-fast integration with modern JavaScript/TypeScript ecosystems.

## 🚀 Quick Start

### 1. Run the Server
You can start multiple nodes on different ports. The cluster will auto-scale automatically when under heavy load.
```bash
# Starts node on default port 6379
cargo run -p server

# Starts additional node for the cluster
cargo run -p server 6380