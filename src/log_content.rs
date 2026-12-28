// log_content.rs

/// Represents the content of a log message.
pub enum LogContent {
    /// Wraps a message
    Message(String),
    /// Wraps an error.
    Error(Box<dyn std::error::Error + Sync + Send + 'static>),
}
