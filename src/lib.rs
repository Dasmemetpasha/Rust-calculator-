//! Library crate root for `rus-calculator`.
//!
//! Exposes the modular components so both the binary entrypoint (`main.rs`)
//! and integration tests (`tests/`) share a single compiled module tree.

pub mod app;
pub mod calculator;
pub mod event;
pub mod history;
pub mod storage;
pub mod ui;
