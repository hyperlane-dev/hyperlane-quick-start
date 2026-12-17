<div align="center">

<img src="https://devhub.vip/pages/docs/img/hyperlane.png" alt="Hyperlane logo" height="140">

# hyperlane-quick-start

**Production-Ready Layered Rust 2024 Service Template for Hyperlane, SeaORM, Redis & Static musl Delivery**

[![Crates.io Version](https://flat.badgen.net/crates/v/hyperlane-quick-start)](https://crates.io/crates/hyperlane-quick-start)
[![Docs.rs](https://img.shields.io/docsrs/hyperlane?style=flat-square&label=hyperlane%20docs)](https://docs.rs/hyperlane/latest/hyperlane/)
[![CI Status](https://img.shields.io/github/actions/workflow/status/hyperlane-dev/hyperlane-quick-start/rust.yml?branch=master&style=flat-square&label=CI)](https://github.com/hyperlane-dev/hyperlane-quick-start/actions/workflows/rust.yml)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[Overview](#overview) · [Quick Start](#quick-start) · [Workspace Architecture](#workspace-architecture) · [Documentation](#documentation) · [Contributing](#contributing)

</div>

---

## Overview

**hyperlane-quick-start** is the official production starter template and layered reference architecture for the [`hyperlane`](https://github.com/hyperlane-dev/hyperlane) web framework. It organizes a full-stack Rust 2024 backend into **5** strictly bounded workspace crates—covering static configuration, environment/Docker/SQL resources, MySQL/PostgreSQL/Redis infrastructure plugins, HTTP application layers, and a unified composition root—ready to deploy via Docker Compose or a zero-libc static `x86_64-unknown-linux-musl` binary.

```mermaid
flowchart TB
    Main["src/main.rs\nExecutable Entry Point"] --> Bootstrap["hyperlane_bootstrap\nEnv · Logger · Runtime · Db · Server"]
    Bootstrap --> Application["hyperlane_application\nControllers · Middleware · Views · Exceptions · Services"]
    Bootstrap --> Plugin["hyperlane_plugin\nMySQL · PostgreSQL · Redis · Env · Logger · Process · Shutdown"]
    Application --> Plugin
    Plugin --> Config["hyperlane_config\nStatic Framework & App Constants"]
    Plugin --> Resources["hyperlane_resources\nEnv Files · Dockerfiles · SQL · Templates"]
    Plugin --> Datastores["External Infrastructure\nMySQL · PostgreSQL · Redis"]
```

---

## Quick Start

Start the full stack (MySQL, PostgreSQL, Redis, and the release server) with Docker Compose:

```sh
git clone https://github.com/hyperlane-dev/hyperlane-quick-start.git
cd hyperlane-quick-start
docker compose up -d
```

Open `http://127.0.0.1:65002`. The executable entry point wires all bootstrap stages cleanly:

```rust
use {
    hyperlane_bootstrap::{
        application::{db::DbBootstrap, env::EnvBootstrap, logger::LoggerBootstrap},
        common::{BootstrapAsyncInit, BootstrapSyncInit},
        framework::{runtime::RuntimeBootstrap, server::ServerBootstrap},
    },
    hyperlane_plugin::{
        common::GetOrInit,
        env::{EnvConfig, EnvPlugin},
        process::ProcessPlugin,
    },
};

fn main() {
    EnvBootstrap::init();
    LoggerBootstrap::init();
    EnvConfig::log_config();
    let env_config: &EnvConfig = EnvPlugin::get_or_init();
    RuntimeBootstrap::init().get_runtime().block_on(async move {
        DbBootstrap::init().await;
        ProcessPlugin::create(env_config.get_server_pid_file_path(), || async {
            ServerBootstrap::init().await;
        })
        .await;
    });
}
```

Verify the workspace locally:

```sh
crate fmt --check
hyperlane fmt --check
cargo fmt --all -- --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo test --workspace --all-features
cargo check --release --workspace --all-features
```

---

## Workspace Architecture

All crates share a unified version in root [`Cargo.toml`](./Cargo.toml) (Rust edition `2024`, resolver `3`):

| Crate                                              | Path           | crates.io                                                                                                              | docs.rs                                                                                                                    | Responsibility                                                                                              |
| :------------------------------------------------- | :------------- | :--------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------- |
| `hyperlane-quick-start`                            | `.` (`src/`)   | [![crates.io](https://flat.badgen.net/crates/v/hyperlane-quick-start)](https://crates.io/crates/hyperlane-quick-start) | N/A (binary)                                                                                                               | Executable entry point wiring bootstrap, process PID lifecycle, and Tokio runtime                           |
| [`hyperlane_resources`](./resources/README.md)     | `resources/`   | [![crates.io](https://flat.badgen.net/crates/v/hyperlane_resources)](https://crates.io/crates/hyperlane_resources)     | [![docs.rs](https://img.shields.io/docsrs/hyperlane_resources?style=flat-square)](https://docs.rs/hyperlane_resources)     | Dev/release `.env` templates, Dockerfiles, Compose files, SQL scripts, and HTML/static asset paths          |
| [`hyperlane_config`](./config/README.md)           | `config/`      | [![crates.io](https://flat.badgen.net/crates/v/hyperlane_config)](https://crates.io/crates/hyperlane_config)           | [![docs.rs](https://img.shields.io/docsrs/hyperlane_config?style=flat-square)](https://docs.rs/hyperlane_config)           | Static application and framework constants (logger defaults, logo URL, cache-control headers)               |
| [`hyperlane_plugin`](./plugin/README.md)           | `plugin/`      | [![crates.io](https://flat.badgen.net/crates/v/hyperlane_plugin)](https://crates.io/crates/hyperlane_plugin)           | [![docs.rs](https://img.shields.io/docsrs/hyperlane_plugin?style=flat-square)](https://docs.rs/hyperlane_plugin)           | Infrastructure plugins (`database`, `env`, `logger`, `mysql`, `postgresql`, `process`, `redis`, `shutdown`) |
| [`hyperlane_application`](./application/README.md) | `application/` | [![crates.io](https://flat.badgen.net/crates/v/hyperlane_application)](https://crates.io/crates/hyperlane_application) | [![docs.rs](https://img.shields.io/docsrs/hyperlane_application?style=flat-square)](https://docs.rs/hyperlane_application) | Business layers: controllers, services, repositories, mappers, models, middleware, views, exceptions        |
| [`hyperlane_bootstrap`](./bootstrap/README.md)     | `bootstrap/`   | [![crates.io](https://flat.badgen.net/crates/v/hyperlane_bootstrap)](https://crates.io/crates/hyperlane_bootstrap)     | [![docs.rs](https://img.shields.io/docsrs/hyperlane_bootstrap?style=flat-square)](https://docs.rs/hyperlane_bootstrap)     | Composition root initializing env, logger, runtime, databases, and the Hyperlane HTTP server                |

---

## Documentation

- **[Hyperlane API Reference](https://docs.rs/hyperlane/latest/hyperlane/)** — Framework HTTP/1.x, HTTP/2, HTTP/3, hook, and macro documentation on docs.rs.
- **[Development & Release Environment Profiles](./resources/env/)** — `resources/env/dev/server.env` (debug builds) and `resources/env/release/server.env` (release and Docker builds).
- **[Docker & Compose Topology](./compose.yaml)** — Two-stage static musl Alpine build with isolated MySQL, PostgreSQL, and Redis services.
- **[GitHub Releases](https://github.com/hyperlane-dev/hyperlane-quick-start/releases)** — Prebuilt static `x86_64-unknown-linux-musl` binaries and release history.

---

## Contributing

https://github.com/hyperlane-dev/hyperlane-quick-start/pulls

## License

This project is licensed under the MIT License. See the [LICENSE](./LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
