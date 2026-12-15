<div align="center">

<img src="https://devhub.vip/pages/docs/img/hyperlane.png" alt="hyperlane_bootstrap logo" height="120">

# hyperlane_bootstrap

**Composition Root & Lifecycle Bootstrap Layer**

[![Crates.io Version](https://flat.badgen.net/crates/v/hyperlane_bootstrap)](https://crates.io/crates/hyperlane_bootstrap)
[![Docs.rs](https://img.shields.io/docsrs/hyperlane_bootstrap?style=flat-square)](https://docs.rs/hyperlane_bootstrap)
[![CI Status](https://img.shields.io/github/actions/workflow/status/hyperlane-dev/hyperlane-quick-start/rust.yml?branch=master&style=flat-square&label=CI)](https://github.com/hyperlane-dev/hyperlane-quick-start/actions/workflows/rust.yml)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/hyperlane_bootstrap/latest/)

</div>

---

## Overview

`hyperlane_bootstrap` is the composition root of [`hyperlane-quick-start`](../README.md), orchestrating environment loading, logger setup, Tokio runtime construction, MySQL/PostgreSQL/Redis initialization, and Hyperlane server startup with graceful shutdown wiring.

## Installation

```sh
cargo add hyperlane_bootstrap
```

## Usage

```rust
use hyperlane_bootstrap::{
    application::{db::DbBootstrap, env::EnvBootstrap, logger::LoggerBootstrap},
    common::{BootstrapAsyncInit, BootstrapSyncInit},
    framework::{runtime::RuntimeBootstrap, server::ServerBootstrap},
};

fn boot() {
    EnvBootstrap::init();
    LoggerBootstrap::init();
    RuntimeBootstrap::init().get_runtime().block_on(async {
        DbBootstrap::init().await;
        ServerBootstrap::init().await;
    });
}
```

## Verification

```sh
crate fmt --check
hyperlane fmt --check
cargo clippy -p hyperlane_bootstrap --all-features --all-targets -- -D warnings
cargo test -p hyperlane_bootstrap --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
