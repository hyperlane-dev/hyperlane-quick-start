//! hyperlane_resources
//!
//! Resource module containing static assets, SQL scripts, Docker configurations, environment files, and templates used by the Hyperlane framework.

#![recursion_limit = "1024"]

pub mod docker;
pub mod env;
pub mod sql;
pub mod templates;

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;
