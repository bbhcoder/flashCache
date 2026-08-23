# ⚡ Flash Cache

**A Redis-inspired, async, in-memory data store built in Rust — designed for higher concurrent throughput than a single-threaded cache.**

[![crates.io](https://img.shields.io/crates/v/flash-cache-server.svg)](https://crates.io/crates/flash-cache-server)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](#license)
[![Rust](https://img.shields.io/badge/rust-2021-orange.svg)](#)

Flash Cache is a key-value store that speaks a **RESP-inspired wire protocol** (the same request framing Redis clients already know: `*<n>\r\n$<len>\r\n<bytes>\r\n...`), but is architected around **Tokio's async runtime** with a task-per-connection model and a **sharded storage engine**, instead of the classic single-threaded event loop. The goal: keep the simplicity of a Redis-like command set while giving the scheduler room to use every core on the box.

> **Redis-like, not Redis-compatible.** Flash Cache parses RESP-style requests, but every response is currently framed as a simple string/error (`+...\r\n` / `-...\r\n`), so off-the-shelf Redis clients (`redis-cli`, `ioredis`, `redis-py`, ...) will **not** work against it yet. Use the [`flash-cache-cli`](#cli) or the [Node.js SDK](https://www.npmjs.com/package/flash-cache-client) instead. See [Known Limitations](#known-limitations).

---

## Why Flash Cache

| | Redis (classic) | Flash Cache |
|---|---|---|
| Command execution | single-threaded event loop | async task per connection, sharded state |
| Namespacing | manual key prefixing | built-in `PROJECT` namespaces |
| Bulk key grouping | `SCAN` + pattern matching | native `GSET` / `GKEYS` / `GDEL` groups |
| Access control | ACL (optional, opt-in) | per-key prefix ACL, project-scoped |
| Persistence | RDB snapshot + AOF | snapshot + AOF, replayed on boot |
| Cluster routing | Redis Cluster (hash slots) | lightweight primary/replica routing table |

Flash Cache is **early-stage software** — see [Project Status](#project-status--known-limitations) before using it for anything beyond experimentation.

---

## Workspace layout

This repository is a Cargo workspace made up of focused crates:

| Crate | Purpose |
|---|---|
| `flash-cache-core` | Shared types (`Command`) and the `FlashError` / `Result` used everywhere |
| `flash-cache-protocol` | Zero-copy-ish RESP-style request parser (`*`, `$`, integers, arrays) |
| `flash-cache-storage` | Sharded in-memory store (16 shards), ACL, consistent-hash cluster routing table, AOF/snapshot persistence |
| `flash-cache-exec` | Command dispatcher, auth guard, replication forwarding |
| `flash-cache-net` | Tokio TCP listener + per-connection worker loop |
| `flash-cache-server` | The node binary — starts networking, background GC, and the QPS-based cluster monitor |
| `flash-cache-cli` | Minimal interactive REPL client |
| `flash-cache-client` (`sdk/`) | Node.js native bindings (napi-rs) — published separately to npm |
| `flash-cache-bench` | Simple concurrent SET/GET stress-test tool |

---

## Installation

```bash
# Run the server node (defaults to port 6379, same as Redis, for familiarity)
cargo install flash-cache-server
flash-cache-server 6379

# Talk to it with the bundled CLI
cargo install flash-cache-cli
flash-cache-cli 6379
```

Or build from source:

```bash
git clone https://github.com/bbhcoder/flashCache
cd flashCache
cargo build --release
./target/release/flash-cache-server 6379
```

---

## Quick start

```
flash> AUTH root
OK
flash> PROJECT my-app
OK
flash> SET session:42 "abc123" EX 60
OK
flash> GET session:42
abc123
flash> GSET user:1 "alice" team-a
OK
flash> GKEYS team-a
team-a:user:1
flash> SAVE
OK
```

## Command reference

| Command | Args | Description |
|---|---|---|
| `PING` | – | Liveness check, replies `PONG` |
| `AUTH` | `<username>` | Authenticates the connection for the current session |
| `PROJECT` | `<name>` \| `reset` | Switches the active namespace; all keys are transparently prefixed `project:key` |
| `SET` | `<key> <value> [EX <seconds>]` | Sets a key, optionally with a TTL |
| `GET` | `<key>` | Reads a key, returns `(nil)` if absent or expired |
| `EXPIRE` | `<key> <seconds>` | Attaches/refreshes a TTL on an existing key |
| `GSET` | `<key> <value> <group>` | Sets a key as a member of a named group |
| `GKEYS` | `<group>` | Lists all keys currently in a group |
| `GDEL` | `<group>` | Deletes an entire group and its keys |
| `SAVE` | – | Forces a snapshot to disk (requires admin permission) |

All mutating commands (`SET`, `EXPIRE`, `GSET`, `GDEL`) are appended to the AOF and replayed automatically on the next boot.

## Persistence

On startup, `flash-cache-server`:
1. Loads the latest on-disk snapshot (if any).
2. Replays the append-only file (AOF) from the beginning to reconstruct any writes made since that snapshot.

`SAVE` triggers an explicit snapshot (encoded with `bincode`); the AOF continues to capture writes in between snapshots so a crash never loses committed data. The AOF file is per-port (`appendonly_<port>.aof`), but the snapshot file (`dump.fdb`) is **not** — running multiple nodes from the same working directory will have them overwrite each other's snapshot. Launch each node from its own directory until this is addressed.

## Clustering & replication

Each node maintains a **consistent-hash ring** (FNV-1a hashing, 3 virtual points per node) mapping keys to a primary/replica pair. When a write lands on the primary for a key, Flash Cache asynchronously forwards the same command to the configured replica. If a node receives a request it doesn't own, it responds with `MOVED <primary-address>` so a cluster-aware client can retry against the right node.

By default, every node's ring is seeded with three well-known addresses — `127.0.0.1:6379`, `:6380`, `:6381` — regardless of how many of them are actually running. If you start a single node, some keys may hash to a peer address nothing is listening on, and you'll see `MOVED` for those keys until you bring the other nodes up. Keep this in mind for single-node experimentation.

A background monitor tracks requests-per-second and adjusts the routing table when load crosses configurable thresholds — see [Known Limitations](#known-limitations) regarding its current scope.

## Access control

Flash Cache ships a project-scoped ACL: users are granted **Read**, **Write**, or **Admin** permissions against key *prefixes*. `PROJECT` namespacing means the same ACL rules apply consistently whether a client is working under `team-a:*` or `team-b:*`.

## Benchmarking

The workspace includes a small stress-testing binary:

```bash
cargo run --release -p flash-cache-bench
```

It opens 50 concurrent connections and fires 2,000 SET/GET pairs each, reporting the achieved requests-per-second against your own hardware. It does **not** ship comparative numbers against Redis or any other store — run your own comparison for your workload before drawing conclusions.

---

## Project status & known limitations

Flash Cache is **alpha-quality software**. All crates (including the storage engine) are implemented and internally consistent, but the project has not yet had a production shakeout. Before relying on it, be aware of:

- ⚠️ **`AUTH` does not currently verify a password** — it accepts any username as-is. Do not expose a Flash Cache node to an untrusted network until credential verification is implemented.
- ⚠️ **Inter-node replication authenticates with a fixed, non-configurable username** and no password — treat replica ports as trusted-network-only for now.
- ⚠️ **The cluster auto-scaler adjusts the routing table but does not provision or start new node processes.** Scaling "up" currently just adds an address to the routing table — make sure a real node is actually listening there, or requests will fail.
- The wire protocol is RESP-*inspired* for requests but responses are not full RESP — general-purpose Redis client libraries are not compatible.
- Read path (`GET`) currently takes an exclusive (write) lock on its shard rather than a shared read lock — a side effect of lazily evicting expired keys on read — which limits concurrent-read throughput on a hot shard.
- The default cluster topology assumes three fixed peer addresses (see [Clustering & replication](#clustering--replication)); single-node setups may see occasional `MOVED` responses.
- The on-disk snapshot file is shared across nodes rather than namespaced per port (see [Persistence](#persistence)).
- `GKEYS` and `GDEL` only check that a user is authenticated, not that they hold the relevant group's Write permission — unlike `SET`/`GET`, which do enforce per-key ACL checks.
- Fixed 8 KB read buffer per connection (server, CLI, and SDK) — very large values or long pipelines beyond that size are not yet supported.
- No automated test suite yet.

Issues and PRs addressing any of the above are very welcome.

## License

MIT — see the `LICENSE` file in each crate.
