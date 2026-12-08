//! hyperlane_plugin
//!
//! Plugin layer providing environment configuration, database connections, logging, process management, and shutdown handling for the Hyperlane framework.

#![recursion_limit = "1024"]

pub mod common;
pub mod database;
pub mod env;
pub mod logger;
pub mod mysql;
pub mod postgresql;
pub mod process;
pub mod redis;
pub mod shutdown;

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;

use common::*;

use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use {
    color_output::*,
    file_operation::*,
    hyperlane::*,
    instrument_level::*,
    log::*,
    lombok_macros::*,
    sea_orm::{ConnectionTrait, Database, DatabaseBackend, DatabaseConnection, DbErr, Statement},
    server_manager::*,
};
