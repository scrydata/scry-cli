//! scry-cli library — exposes the CLI modules for integration testing and
//! for the `scry` binary.
//!
//! The binary (`src/main.rs`) keeps its own private `mod` declarations; this
//! library re-exports the modules that tests and external tooling need
//! (`client`, `commands`, `resolve`, …) without duplicating their bodies.

pub mod client;
pub mod commands;
pub mod config;
pub mod dvcs;
pub mod error;
pub mod migration_detector;
pub mod output;
pub mod repo_config;
pub mod resolve;
pub mod tunnel;
