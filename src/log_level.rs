// log_level.rs -> LogLevel Enum

/// Represents the priority of the log entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    /// Represents an informational message.
    Info,
    /// Represents a warning.
    Warning,
    /// Represents an error.
    Error,
    /// Represents a debug message.
    Debug,
    /// Represents a trace message.
    Tracing,
}

impl LogLevel {
    /// Returns the string representation of the log level.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warning => "WARN",
            Self::Error => "ERROR",
            Self::Debug => "DEBUG",
            Self::Tracing => "TRACE",
        }
    }

    /// Return the string that represents the ascii colored string.
    pub fn as_colored_str(&self) -> &'static str {
        match self {
            Self::Info => "\x1B[94mINFO\x1b[0m",
            Self::Warning => "\x1B[93mWARN\x1b[0m",
            Self::Error => "\x1B[91mERROR\x1b[0m",
            Self::Debug => "\x1B[90mDEBUG\x1b[0m",
            Self::Tracing => "\x1B[92mTRACE\x1b[0m",
        }
    }
}
