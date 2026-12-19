//! Core contract of the folia v0.1.5 (Yolu) rewrite.
//!
//! Everything in `types` and `bridge` is generated from the v0.1.5 APK:
//! record/enum shapes come from `classes.dex` (uniffi-generated Kotlin bindings),
//! method names come from `libyolu_core.so` uniffi metadata.
//!
//! The real implementation will be a UniFFI/JNI wrapper around the Rust core;
//! `mock::MockBridge` is an in-memory stand-in used by `yolu-ui` while the UI is built.

pub mod bridge;
pub mod error;
pub mod mock;
pub mod types;

pub use bridge::{WallBoard, YoluBridge};
pub use mock::{MockBridge, MockWallBoard};
pub use error::BridgeError;
pub use types::*;
