<div align="center">

<img src="https://devhub.vip/pages/docs/img/hyperlane.png" alt="hyperlane_plugin logo" height="120">

# hyperlane_plugin

**Infrastructure Adapters for Databases, Environment, Logging, Process & Shutdown**

[![Crates.io Version](https://flat.badgen.net/crates/v/hyperlane_plugin)](https://crates.io/crates/hyperlane_plugin)
[![Docs.rs](https://img.shields.io/docsrs/hyperlane_plugin?style=flat-square)](https://docs.rs/hyperlane_plugin)
[![CI Status](https://img.shields.io/github/actions/workflow/status/hyperlane-dev/hyperlane-quick-start/rust.yml?branch=master&style=flat-square&label=CI)](https://github.com/hyperlane-dev/hyperlane-quick-start/actions/workflows/rust.yml)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/hyperlane_plugin/latest/)

</div>

---

## Overview

`hyperlane_plugin` is the infrastructure adapter crate of [`hyperlane-quick-start`](../README.md), providing `OnceLock`-backed runtime adapters for environment loading, rotating file/console logging, MySQL/PostgreSQL/Redis connectivity, topological schema auto-creation, PID file management, and graceful shutdown hooks.

## Installation

```sh
cargo add hyperlane_plugin
```

## Usage

```rust
use hyperlane_plugin::{
    common::GetOrInit,
    env::{EnvConfig, EnvPlugin},
};

let env_config: &EnvConfig = EnvPlugin::get_or_init();
assert!(!env_config.get_server_pid_file_path().is_empty());
```

## Verification

```sh
crate fmt --check
hyperlane fmt --check
cargo clippy -p hyperlane_plugin --all-features --all-targets -- -D warnings
cargo test -p hyperlane_plugin --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
