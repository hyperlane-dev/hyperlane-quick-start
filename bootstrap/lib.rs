//! hyperlane_bootstrap
//!
//! Bootstrap layer providing initialization logic for environment, database, logger, server configuration, runtime, and server startup.

#![recursion_limit = "1024"]

pub mod application;
pub mod common;
pub mod framework;

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;

use common::*;

use std::sync::Arc;

use {hyperlane::tokio::sync::RwLock, hyperlane::*, log::*, lombok_macros::*};
