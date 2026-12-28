//! # Furious Logger
//!
//! Furious Logger is a lightweight logging library for Rust applications.
//!
//! It provides a global logger that stores log entries in an internal
//! buffer and writes them to the console or a configured log file.
//!
//! The logger is ready to use immediately. It is automatically
//! initialised on first access with predefined default settings.
//! No manual initialisation or configuration is required.
//!
//! ## Features
//!
//! - Global logger instance.
//! - Multiple log levels: Info, Warning, Error, Debug and Tracing.
//! - Support for text messages and error objects.
//! - Automatic timestamps and source code location information.
//! - Buffered file logging.
//! - Configurable log file name.
//! - Optional periodic autosave.
//! - Thread-safe access to the logger.
//!
//! ## Default Configuration
//!
//! The logger uses the following default settings:
//!
//! | Setting | Default value |
//! |---------|---------------|
//! | Log file name | `main.log` |
//! | Autosave interval | 300 seconds |
//! | Autosave | Disabled |
//!
//! ## Basic Usage
//!
//! No initialisation is required. Logging can begin immediately.
//!
//! ```
//! use furious_logger::{LogContent, LogLevel, Logger};
//!
//! Logger::log(
//!     LogLevel::Info,
//!     Some(LogContent::Message("Application started".to_string())),
//! );
//!
//! // Write buffered log entries to the log file.
//! Logger::save_buffer();
//! ```
//!
//! ## Error Logging
//!
//! Errors can be passed directly to the logger using `LogContent::Error`.
//!
//! ```
//! use furious_logger::{LogContent, LogLevel, Logger};
//! use std::io;
//!
//! let error = io::Error::other("File could not be opened");
//!
//! Logger::log(
//!     LogLevel::Error,
//!     Some(LogContent::Error(Box::new(error))),
//! );
//! ```
//!
//! ## Optional Autosave
//!
//! Automatic saving is an optional feature. It can be enabled when
//! periodic saving of buffered log entries is required.
//!
//! ```
//! use furious_logger::Logger;
//!
//! Logger::set_interval(60);
//! Logger::start_autosave();
//!
//! // Stop automatic saving when it is no longer needed.
//! Logger::stop_autosave();
//! ```

mod log_content;
mod log_level;
mod log_message;
mod logger;

pub use log_content::LogContent;
pub use log_level::LogLevel;
pub use logger::Logger;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_level_as_str() {
        assert_eq!(LogLevel::Info.as_str(), "INFO");
        assert_eq!(LogLevel::Warning.as_str(), "WARN");
        assert_eq!(LogLevel::Error.as_str(), "ERROR");
        assert_eq!(LogLevel::Debug.as_str(), "DEBUG");
        assert_eq!(LogLevel::Tracing.as_str(), "TRACE");
    }

    #[test]
    fn test_log_content_message() {
        let content = LogContent::Message("Testnachricht".to_string());

        match content {
            LogContent::Message(message) => {
                assert_eq!(message, "Testnachricht");
            }
            LogContent::Error(_) => panic!("Falsche LogContent-Variante"),
        }
    }

    #[test]
    fn test_log_content_error() {
        let content = LogContent::Error(Box::new(std::io::Error::other("Testfehler")));

        match content {
            LogContent::Error(error) => {
                assert_eq!(error.to_string(), "Testfehler");
            }
            LogContent::Message(_) => panic!("Falsche LogContent-Variante"),
        }
    }
}
