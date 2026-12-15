<div align="center">

<img src="https://devhub.vip/pages/docs/img/hyperlane.png" alt="hyperlane_application logo" height="120">

# hyperlane_application

**Application Layer for Controllers, Services, Middleware, Views & Exception Hooks**

[![Crates.io Version](https://flat.badgen.net/crates/v/hyperlane_application)](https://crates.io/crates/hyperlane_application)
[![Docs.rs](https://img.shields.io/docsrs/hyperlane_application?style=flat-square)](https://docs.rs/hyperlane_application)
[![CI Status](https://img.shields.io/github/actions/workflow/status/hyperlane-dev/hyperlane-quick-start/rust.yml?branch=master&style=flat-square&label=CI)](https://github.com/hyperlane-dev/hyperlane-quick-start/actions/workflows/rust.yml)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/hyperlane_application/latest/)

</div>

---

## Overview

`hyperlane_application` is the application-layer crate of [`hyperlane-quick-start`](../README.md), providing HTTP controllers, domain services, persistence repositories and mappers, response models, request/response middleware, views, and panic/error hooks wired into Hyperlane's `ServerHook` lifecycle.

## Installation

```sh
cargo add hyperlane_application
```

## Usage

```rust
use hyperlane_application::model::response::common::{ApiResponse, ApiResponseStatus};

let payload: ApiResponse<&str> = ApiResponse::new(ApiResponseStatus::Success, "ready");
let json: String = payload.try_to_json_string().unwrap();
assert!(json.contains("ready"));
```

## Verification

```sh
crate fmt --check
hyperlane fmt --check
cargo clippy -p hyperlane_application --all-features --all-targets -- -D warnings
cargo test -p hyperlane_application --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
