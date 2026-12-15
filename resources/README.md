<div align="center">

<img src="https://devhub.vip/pages/docs/img/hyperlane.png" alt="hyperlane_resources logo" height="120">

# hyperlane_resources

**Environment Templates, Docker Manifests, SQL Scripts & Static Resource Paths**

[![Crates.io Version](https://flat.badgen.net/crates/v/hyperlane_resources)](https://crates.io/crates/hyperlane_resources)
[![Docs.rs](https://img.shields.io/docsrs/hyperlane_resources?style=flat-square)](https://docs.rs/hyperlane_resources)
[![CI Status](https://img.shields.io/github/actions/workflow/status/hyperlane-dev/hyperlane-quick-start/rust.yml?branch=master&style=flat-square&label=CI)](https://github.com/hyperlane-dev/hyperlane-quick-start/actions/workflows/rust.yml)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/hyperlane_resources/latest/)

</div>

---

## Overview

`hyperlane_resources` is the resource-layer crate of [`hyperlane-quick-start`](../README.md), organizing development and release `.env` templates, two-stage Alpine/musl Dockerfiles, Docker Compose topologies, SQL bootstrap scripts, and canonical resource path constants.

## Installation

```sh
cargo add hyperlane_resources
```

## Usage

```rust
use hyperlane_resources::{
    docker::path::SERVER_DOCKERFILE_PATH,
    env::path::SERVER_ENV_FILE_PATH,
};

assert!(SERVER_ENV_FILE_PATH.ends_with("server.env"));
assert!(SERVER_DOCKERFILE_PATH.ends_with("server.dockerfile"));
```

## Verification

```sh
crate fmt --check
hyperlane fmt --check
cargo clippy -p hyperlane_resources --all-features --all-targets -- -D warnings
cargo test -p hyperlane_resources --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
