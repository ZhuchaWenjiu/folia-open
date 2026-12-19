//! `BridgeError` mirrors the Kotlin `BridgeException` sealed hierarchy found in v0.1.5 dex.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BridgeError {
    #[error("directory error: {0}")]
    Directory(String),
    #[error("error handler: {0}")]
    ErrorHandler(String),
    #[error("invalid directory: {0}")]
    InvalidDirectory(String),
    #[error("library error: {0}")]
    Library(String),
    #[error("no audio device: {0}")]
    NoAudioDevice(String),
    #[error("online error: {0}")]
    Online(String),
    #[error("playback error: {0}")]
    Playback(String),
    #[error("playback stopped: {0}")]
    PlaybackStopped(String),
    #[error("settings error: {0}")]
    Settings(String),
    #[error("translation error: {0}")]
    Translation(String),
    #[error("{0}")]
    Other(String),
}

impl Default for BridgeError {
    fn default() -> Self {
        BridgeError::Other(String::new())
    }
}
