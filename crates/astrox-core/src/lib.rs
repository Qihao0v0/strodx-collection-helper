//! AstroDX Collection Helper - Core library
//!
//! Provides chart parsing, collection management, and filesystem operations
//! for the AstroDX rhythm game simulator.

#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

pub mod cleanup;
pub mod collection;
pub mod error;
pub mod fs;
pub mod game;
pub mod import;
pub mod index;
pub mod manifest;
pub mod parser;
pub mod types;
pub mod validate;

pub use error::CoreError;
