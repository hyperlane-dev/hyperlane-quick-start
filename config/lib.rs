//! hyperlane_config
//!
//! Configuration layer containing application-level and framework-level constants for logging, caching, and static assets.

#![recursion_limit = "1024"]

pub mod application;
pub mod framework;

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;
