use thiserror::Error;

/// Errors returned by Pyra plugins and SDK operations.
#[derive(Debug, Error)]
pub enum SdkError {
    #[error("plugin '{0}' not found")]
    PluginNotFound(String),

    #[error("invalid setting '{key}' for plugin '{plugin}': {reason}")]
    InvalidSetting {
        plugin: String,
        key: String,
        reason: String,
    },

    #[error("hook rejected: {0}")]
    HookRejected(String),

    #[error("command '{0}' execution failed: {1}")]
    CommandFailed(String, String),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("{0}")]
    Other(String),
}

pub type SdkResult<T> = Result<T, SdkError>;
