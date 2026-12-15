<div align="center">

<img src="https://devhub.vip/pages/docs/img/hyperlane.png" alt="hyperlane_config logo" height="120">

# hyperlane_config

**Static Application & Framework Configuration Layer**

[![Crates.io Version](https://flat.badgen.net/crates/v/hyperlane_config)](https://crates.io/crates/hyperlane_config)
[![Docs.rs](https://img.shields.io/docsrs/hyperlane_config?style=flat-square)](https://docs.rs/hyperlane_config)
[![CI Status](https://img.shields.io/github/actions/workflow/status/hyperlane-dev/hyperlane-quick-start/rust.yml?branch=master&style=flat-square&label=CI)](https://github.com/hyperlane-dev/hyperlane-quick-start/actions/workflows/rust.yml)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/hyperlane_config/latest/)

</div>

---

## Overview

`hyperlane_config` is the static configuration crate of [`hyperlane-quick-start`](../README.md), holding compile-time application and framework constants without coupling to database pools or HTTP route handlers.

## Installation

```sh
cargo add hyperlane_config
```

## Usage

```rust
use hyperlane_config::{
    application::{logger::LOG_LEVEL_FILTER, logo_img::LOGO_IMG_URL},
    framework::DEFAULT_CACHE_CONTROL_STATIC_ASSETS,
};

let _level = LOG_LEVEL_FILTER;
assert!(LOGO_IMG_URL.starts_with("https://"));
assert!(DEFAULT_CACHE_CONTROL_STATIC_ASSETS.contains("immutable"));
```

## Verification

```sh
crate fmt --check
hyperlane fmt --check
cargo clippy -p hyperlane_config --all-features --all-targets -- -D warnings
cargo test -p hyperlane_config --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
