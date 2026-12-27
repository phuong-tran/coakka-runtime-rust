# coakka-runtime-rust

![CoAkka](https://raw.githubusercontent.com/phuong-tran/coakka-samples/a539dfcd7dc8d93c5b1c61b1324899af13d47ca6/docs/common/assets/brand/coakka-logo.png)

**Your work. Your language. Connected.**

CoAkka Runtime for Rust 3.4.1 lets you register handlers by name, send requests
and one-way events, and receive replies or deadletters. A Rust service can
talk to services in other languages using the same routing rules.

[CoAkka Portal](https://coakka.io) · [Source code](https://github.com/phuong-tran/coakka-runtime-rust) · [Benchmarks](https://github.com/phuong-tran/coakka-publish/blob/main/coakka-runtime/benchmark/README.md) · [Replay guide](https://github.com/phuong-tran/coakka-publish/blob/main/docs/pi5-benchmark-quickstart.md)

[CoAkka HTTP Runtime](https://github.com/phuong-tran/coakka-publish/tree/main/coakka-http-runtime) serves HTTP APIs and web content.
[CoAkka Logger](https://github.com/phuong-tran/coakka-samples/blob/main/docs/coakka-logger/README.md) provides bounded application logging.

## Contents

- [Overview](#overview)
- [Install and quickstart](#install-and-quickstart)
- [Compatibility and versions](#compatibility-and-versions)
- [Upgrade or migrate](#upgrade-or-migrate)
- [Features and guides](#features-and-guides)
  - [Connection strategy](#connection-strategy)
  - [TCP and credentials](#tcp-and-credentials)
  - [Monitoring](#monitoring)
  - [File and Stream Lane](#file-and-stream-lane)
- [Deployment](#deployment)
- [Samples, benchmarks and support](#samples-benchmarks-and-support)
- [Sponsorship](#sponsorship)
- [License](#license)

## Overview

An HTTP handler can ask a named Rust pricing service for a quote and log the
result. Each product also works independently. Core handles routing,
correlation, timeouts and transport. Rust handlers receive owned messages.
Use [the Runtime reference](https://github.com/phuong-tran/coakka-publish/blob/main/docs/coakka-runtime/reference/README.md)
for network, security and resource controls.

- Use `RuntimeHost::ask_json` for a reply and `submit_envelope` for a
  [one-way event](https://github.com/phuong-tran/coakka-samples/blob/main/docs/coakka-runtime/explanation/runtime-message-and-routing-model.md).
  Core matches replies and reports timeouts and deadletters.
- Remote handlers can use [TCP with TLS or mutual TLS](https://github.com/phuong-tran/coakka-publish/blob/main/docs/coakka-runtime/reference/tls-and-mtls.md).
  Check accepted settings on the running host before relying on a feature.
- Use [File Lane](https://github.com/phuong-tran/coakka-samples/blob/main/docs/coakka-runtime/guides/runtime-file-transfer.md)
  for bulk transfers and [Stream Lane](https://github.com/phuong-tran/coakka-samples/blob/main/docs/coakka-runtime/guides/runtime-streaming.md)
  for ordered chunks. Keep message handlers short while transfers run.

## Install and quickstart

Install Rust 1.77.2 or newer. The crate contains the Rust source.
Download the matching [Core 3.4 SDK and checksums](https://github.com/phuong-tran/coakka-publish/tree/main/coakka-runtime/native/releases/3.4%2B2af7d7bbff82400ef7a4193ea74e764c67c8e5e8).
The SDK archive SHA-256 is
`79e06520d250fb234ee3d8dc6413b65d10649dddf54840b55e13045a15395d0a`.
The crate's `native-lock.json` lists the SHA-256 of each platform image.
Cargo builds without downloading the SDK. Install the native library
before running the program.

On Linux ARM64, start in a new directory containing the verified archive.

```sh
tar -xzf coakka-runtime-native-v2-3.4.tar.gz
export COAKKA_RUNTIME_LIB="$PWD/coakka-runtime-native-v2-3.4/native/linux-aarch64/libcoakka_runtime_v2.so"
cargo new --bin hello
cd hello
cargo add coakka-runtime-rust@=3.4.1
```

On other platforms set `COAKKA_RUNTIME_LIB` to the absolute path to the
corresponding file in the table below. On Windows use the MSVC toolchain
and set `$env:COAKKA_RUNTIME_LIB` in PowerShell. For example, from the
directory containing the extracted SDK on Windows x64, run

```powershell
$env:COAKKA_RUNTIME_LIB = (Resolve-Path './coakka-runtime-native-v2-3.4/native/windows-x86_64/libcoakka_runtime_v2.dll').Path
```

To build from the [source repository](https://github.com/phuong-tran/coakka-runtime-rust), clone it beside your
`hello` project. In place of the registry command, run
`cargo add --path ../coakka-runtime-rust` from `hello`.
The same native SDK is required for both installation methods.

For desktop apps, see [CoAkka Tauri Intents](https://github.com/phuong-tran/coakka-runtime-tauri) for the paired Rust dependency and WebView command example.

Choose `windows-aarch64` for a Windows ARM64 process. Replace `src/main.rs`
with the following program.

```rust
use coakka_runtime::{ConnectorStartSpec, DeliveryHint, PayloadIdentity, RouteSpec, RuntimeHost};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut spec = ConnectorStartSpec::new("hello", "local");
    spec.routes
        .push(RouteSpec::single_local("greeting", "127.0.0.1", 19191));
    let host = RuntimeHost::start(spec)?;
    host.register_handler("greeting", |request| {
        RuntimeHost::make_json_reply_from_request_identity(
            &request,
            "greeting",
            r#"{"message":"hello"}"#,
        )
        .ok()
    })?;
    let reply = host.ask_json(
        "caller",
        "greeting",
        "{}",
        PayloadIdentity::json("greeting.request", 1),
        Duration::from_secs(2),
        "hello",
        DeliveryHint::RequireLocal,
    )?;
    println!("{}", reply.payload_utf8());
    drop(host);
    Ok(())
}
```

Run `cargo run`. Expect `{"message":"hello"}`. The caller drops the host
after receiving the reply. Outside its reader thread, dropping the last
host waits for the reader to finish. Keep callbacks bounded.

## Compatibility and versions

Rust 2021, connector **3.4.1**, Core **3.4**, ABI **1**. The first two
numbers select the Core generation and the third is the connector
revision. Use Core build `2af7d7bbff82400ef7a4193ea74e764c67c8e5e8`.

| Target under `native/` | Library | Runtime floor |
| --- | --- | --- |
| linux-aarch64, linux-x86_64 | libcoakka_runtime_v2.so | glibc 2.36 |
| macos-aarch64 | libcoakka_runtime_v2.dylib | macOS 13 |
| windows-x86_64 | libcoakka_runtime_v2.dll | Windows 10 LTSC 2021 |
| windows-aarch64 | libcoakka_runtime_v2.dll | Windows 11 ARM64 |

## Upgrade or migrate

To move from a `coakka-runtime-rs` path dependency, replace its entry with
`coakka-runtime-rust = "=3.4.1"` under `[dependencies]`. Keep
`use coakka_runtime`. Run `cargo check` and commit your updated Cargo.lock.
The old archive included native images. Deploy the matching SDK library
separately with this crate and restart your application.

## Features and guides

A successful `ask_json` returns an owned reply. Match
`CoAkkaError::Deadletter` for a delivery failure and
`CoAkkaError::Timeout` for an expired ask. Use the typed outcome when
deciding what to do next. An event submitted with `submit_envelope`
does not register a pending reply.

### Connection strategy

Omitting `connection_strategy` lets Core 3.4 select multiplexing. To
request it explicitly, set `spec.connection_strategy` to
`Some(TcpConnectionStrategySpec::new(TcpConnectionMode::MULTIPLEXING))`
before startup. Read `host.runtime_startup_config()?.connection.mode` for
the accepted startup value and `host.tcp_connection_config()?` for the
current state. Choose the mode at startup. A call to
`apply_tcp_connection_strategy` on a running host returns
`CoAkkaStatus::BAD_STATE` and preserves the active mode. Start a new host
to change it.

Core 3.4 multiplexing supports up to **8 remote calls per batch** and
**16 in-flight exchanges per connection**. For a pool, `max_connections`
sets the pool size in connections. Benchmark concurrency counts simultaneous
requests from the workload. See [connection strategies](https://github.com/phuong-tran/coakka-publish/blob/main/docs/coakka-runtime/reference/connection-strategies.md).

### TCP and credentials

Choose the network and security modes before starting the host. Changing
either requires a new host. To rotate credentials in the same mode, submit
a newer generation with `host.apply_tcp_security(&spec)?`. Check
`applied()` on the result and read `host.tcp_security_info()?`. A refused
reload leaves the active credentials in place.
See [TLS and mutual TLS](https://github.com/phuong-tran/coakka-publish/blob/main/docs/coakka-runtime/reference/tls-and-mtls.md).

### Monitoring

Monitoring defaults to off. Set `spec.monitor` to
`Some(RuntimeMonitorOptions { enabled: true })` before startup. Read
`host.runtime_startup_config()?.monitor.enabled` to check the accepted
setting. See [monitoring](https://github.com/phuong-tran/coakka-publish/blob/main/docs/coakka-runtime/operations/runtime-monitoring.md).

### File and Stream Lane

Open a `FileLane` or `StreamLane` from trusted application code. Use
`open_owned` when a replica must issue a grant. Keep grant tokens private.
Finish callbacks before closing a lane from the controlling thread.
See [lane ownership and grants](https://github.com/phuong-tran/coakka-samples/blob/main/docs/coakka-runtime/reference/runtime-lane-owner-grants.md).

## Deployment

For deployment on a server, in a container or on an edge device, copy
the matching `native/<target>/<library>` tree beside the executable.
Keep the SDK license material with the file. The application can supply
an explicit path through `RuntimeHost::start_with_runtime_lib`.
An explicit path takes precedence over `COAKKA_RUNTIME_LIB`, which takes
precedence over the executable-relative path. An invalid selection fails.
Install in a trusted directory and verify the image before startup.
Use `host.runtime_lib_path()` to inspect the selected file and
`host.runtime_info()?` to confirm its `git_commit` and `abi_version`.

## Samples, benchmarks and support

- [CoAkka Samples](https://github.com/phuong-tran/coakka-samples) contains runnable examples and guides.
- [CoAkka Publish](https://github.com/phuong-tran/coakka-publish) contains native releases, manifests and [benchmark results](https://github.com/phuong-tran/coakka-publish/blob/main/coakka-runtime/benchmark/README.md).
- Email [support@coakka.io](mailto:support@coakka.io) for technical help and [contact@coakka.io](mailto:contact@coakka.io) for general inquiries.
- Report security issues privately through the [support channel](https://github.com/phuong-tran/coakka-samples/blob/main/docs/common/contact-and-support.md).

## Sponsorship

[Sponsor CoAkka on GitHub](https://github.com/sponsors/phuong-tran).
For sponsorship or licensing, contact [contact@coakka.io](mailto:contact@coakka.io).

## License

The Rust source is licensed under Apache-2.0. The separate native SDK has
its own terms. See the [license map](https://github.com/phuong-tran/coakka-samples/blob/main/docs/common/package-licensing.md).
