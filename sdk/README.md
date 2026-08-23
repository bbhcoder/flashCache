# ⚡ flash-cache-client

**Native Node.js bindings (via [napi-rs](https://napi.rs)) for [Flash Cache](https://crates.io/crates/flash-cache-server) — a Redis-inspired, async, in-memory data store built in Rust.**

[![npm version](https://img.shields.io/npm/v/flash-cache-client.svg)](https://www.npmjs.com/package/flash-cache-client)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](#license)
[![napi-rs](https://img.shields.io/badge/built%20with-napi--rs-purple.svg)](https://napi.rs)

`flash-cache-client` is a thin, native (no WASM, no child process) driver for talking to a running Flash Cache server. Because it's compiled with napi-rs, calls cross the JS↔Rust boundary directly — no serialization through a CLI or a REST layer in between.

> **Note:** Flash Cache's wire protocol is RESP-*inspired*, not RESP-compatible — you cannot use `ioredis`, `node-redis`, or other Redis clients against a Flash Cache server. Use this package instead.

---

## Install

```bash
npm install flash-cache-client
```

Prebuilt native binaries are bundled for:

- Linux x64 (glibc)
- Linux x64 (musl / Alpine)
- Windows x64 (MSVC)

> macOS support is in progress — the current release's Darwin binary naming is inconsistent with the other platforms and may fail to load. Track the crates.io README's [Known Limitations](https://crates.io/crates/flash-cache-server) section, or build from source on macOS in the meantime.

## Quick start

```js
const { FlashClient } = require('flash-cache-client');

async function main() {
  const client = new FlashClient();
  await client.connect('127.0.0.1:6379');

  await client.execute(['AUTH', 'root']);
  await client.execute(['PROJECT', 'my-app']);

  await client.execute(['SET', 'session:42', 'abc123', 'EX', '60']);
  const value = await client.execute(['GET', 'session:42']);
  console.log(value); // "abc123"
}

main().catch(console.error);
```

### ESM / TypeScript

```ts
import { FlashClient } from 'flash-cache-client';

const client = new FlashClient();
await client.connect('127.0.0.1:6379');
await client.execute(['PING']);
```

> **TypeScript users:** type declarations are still a work in progress in this release — `execute()` currently resolves to `string` for every command. Until richer types ship, consider wrapping calls in your own typed helper functions.

## API

### `new FlashClient()`
Creates a client instance. Does not connect until `connect()` is called.

### `client.connect(addr: string): Promise<void>`
Opens a TCP connection to a Flash Cache node, e.g. `"127.0.0.1:6379"`.

### `client.execute(args: string[]): Promise<string>`
Sends a single command as an array of strings (command name first, then arguments — mirroring how you'd type it into the Flash Cache CLI) and resolves with the server's reply as a plain string. Rejects if the connection is closed or the server returns an error.

```js
await client.execute(['SET', 'key', 'value']);
await client.execute(['GSET', 'user:1', 'alice', 'team-a']);
await client.execute(['GKEYS', 'team-a']);
```

## Error handling

Connection failures, protocol errors, and server-side errors (e.g. permission denials) all reject the returned promise with a descriptive message:

```js
try {
  await client.execute(['GET', 'some:key']);
} catch (err) {
  console.error('Flash Cache error:', err.message);
}
```

## Known limitations

- No connection pooling — one `FlashClient` instance owns exactly one TCP connection.
- No automatic reconnect on drop; call `connect()` again after a failure.
- `AUTH` on the server side does not currently verify a password — do not point this client at a Flash Cache node over an untrusted network.
- `.d.ts` type definitions are minimal in this release.

## License

MIT