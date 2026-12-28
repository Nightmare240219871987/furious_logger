// logger.rs
use crate::log_message::LogMessage;
use crate::{log_content::LogContent, log_level::LogLevel};
use std::io::ErrorKind;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Duration;
use std::{
    fs,
    panic::Location,
    sync::{Arc, OnceLock, RwLock},
    thread,
};

/// Stores the global logger instance.
///
/// The logger is initialised only once and can be accessed
/// safely from multiple threads.
static LOGGER: OnceLock<Arc<RwLock<Logger>>> = OnceLock::new();

/// Synchronises filesystem operations.
///
/// Ensures that multiple threads cannot write to the log file
/// simultaneously.
static FILE_OPERATION_CONTROL: Mutex<()> = Mutex::new(());

/// Synchronizes autosave thread lifecycle operations.
static AUTOSAVE_CONTROL: Mutex<()> = Mutex::new(());

/// Provides logging functionality and manages log entries.
pub struct Logger {
    /// Stores log entries temporarily before they are written to a file.
    buffer: Vec<LogMessage>,
    /// Defines the interval between automatic save operations.
    interval: Duration,
    /// Indicates whether the autosave thread should continue running.
    autosave: bool,
    /// Stores the name of the file used for logging.
    filename: String,
    /// Holds the handle of the autosave thread.
    ///
    /// The handle is used to manage the thread and wait for its termination.
    autosave_handle: Option<JoinHandle<()>>,
    /// represents a bool that decide to color the terminal.
    colored: bool,
}

impl Logger {
    /// Logs an entry to the console and stores it in the internal buffer.
    ///
    /// The log entry includes a timestamp and the source location
    /// from which the function was called.
    #[track_caller]
    pub fn log(log_level: LogLevel, log_content: Option<LogContent>) {
        let logger = Logger::get_instance();
        let location = Location::caller();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        let local_time = chrono::Local::now();
        let timestamp = format!("{} {}", local_time.date_naive(), local_time.time());

        let formated_log = Logger::log_format(
            &timestamp,
            &log_level,
            log_content.as_ref(),
            location.line(),
            location.column(),
            location.file(),
            logger.colored,
        );

        logger.buffer.push(LogMessage {
            timestamp,
            log_level,
            log_content,
            line: location.line(),
            column: location.column(),
            file: location.file().to_string(),
        });

        drop(logger);

        println!("{}", formated_log);
    }

    /// Writes the buffered log entries to the configured log file.
    ///
    /// Existing file contents are preserved and new entries are appended.
    ///
    /// If writing fails, the buffered entries are restored so they can
    /// be saved again later.
    pub fn save_buffer() {
        let _saveguard = match FILE_OPERATION_CONTROL.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        let logger = Logger::get_instance();

        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        let buffer = std::mem::take(&mut logger.buffer);
        if buffer.is_empty() {
            drop(logger);
            return;
        }
        let filename = logger.filename.clone();

        drop(logger);

        let result: std::io::Result<()> = (|| {
            let mut content = match fs::read_to_string(&filename) {
                Ok(content) => content,
                Err(err) if err.kind() == ErrorKind::NotFound => String::new(),
                Err(err) => return Err(err),
            };

            for e in &buffer {
                content.push_str(&Logger::log_format(
                    &e.timestamp,
                    &e.log_level,
                    e.log_content.as_ref(),
                    e.line,
                    e.column,
                    e.file.as_str(),
                    false,
                ));
                content.push('\n');
            }

            fs::write(&filename, content.as_bytes())?;

            Ok(())
        })();

        match result {
            Ok(()) => (),
            Err(err) => {
                println!("Cannot write the logfile: {err}");
                let logger = Logger::get_instance();
                let mut logger = match logger.write() {
                    Ok(guard) => guard,
                    Err(_) => return,
                };
                let mut buffer = buffer;
                buffer.append(&mut logger.buffer);
                logger.buffer = buffer;
            }
        }
    }

    /// Sets the name of the log file.
    ///
    /// # Arguments
    ///
    /// * `filename` - The name of the log file.
    ///
    /// The default filename is `main.log`.
    pub fn set_logfilename(filename: String) {
        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        logger.filename = filename;
    }

    /// Sets the interval for the autosave thread.
    ///
    /// # Arguments
    ///
    /// * `intervall_secs` - The interval in seconds.
    ///
    /// The default interval is 300 seconds.
    pub fn set_interval(interval_secs: u64) -> Result<(), &'static str> {
        if interval_secs == 0 {
            return Err("The autosave interval must be greater than zero.");
        }
        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return Err("Failed to acquire logger write lock."),
        };
        logger.interval = Duration::from_secs(interval_secs);
        Ok(())
    }

    ///
    pub fn set_colored(colored: bool) {
        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        logger.colored = colored;
    }

    /// Formats a log entry into a human-readable string.
    ///
    /// The output contains the timestamp, log level, source location
    /// and the corresponding log content.
    fn log_format(
        timestamp: &str,
        log_level: &LogLevel,
        log_content: Option<&LogContent>,
        line: u32,
        column: u32,
        file: &str,
        colored: bool,
    ) -> String {
        match log_content {
            Some(LogContent::Message(message)) => {
                if colored {
                    format!("{} [{}] {}", timestamp, log_level.as_colored_str(), message)
                } else {
                    format!("{} [{}] {}", timestamp, log_level.as_str(), message)
                }
            }
            Some(LogContent::Error(err)) => {
                if colored {
                    format!(
                        "{} [{}] {} {}:{} in {}",
                        timestamp,
                        log_level.as_colored_str(),
                        err,
                        line,
                        column,
                        file,
                    )
                } else {
                    format!(
                        "{} [{}] {} {}:{} in {}",
                        timestamp,
                        log_level.as_str(),
                        err,
                        line,
                        column,
                        file,
                    )
                }
            }
            None => {
                if colored {
                    format!(
                        "{} [{}] {}",
                        timestamp,
                        LogLevel::Error.as_colored_str(),
                        "No content delivered."
                    )
                } else {
                    format!(
                        "{} [{}] {}",
                        timestamp,
                        LogLevel::Error.as_str(),
                        "No content delivered."
                    )
                }
            }
        }
    }

    /// Runs the periodic autosave process.
    ///
    /// Checks whether autosave is enabled, saves the internal buffer
    /// and waits for the configured interval before repeating the process.
    ///
    /// Terminates when autosave is disabled.
    fn autosave_thread() {
        let logger = Logger::get_instance();

        loop {
            let (autosave, interval) = match logger.read() {
                Ok(guard) => (guard.autosave, guard.interval),
                Err(_) => return,
            };

            if !autosave {
                break;
            }

            Logger::save_buffer();

            thread::sleep(interval);

            let autosave = match logger.read() {
                Ok(guard) => guard.autosave,
                Err(_) => return,
            };

            if !autosave {
                break;
            }
        }
    }

    /// Starts the autosave thread.
    ///
    /// The thread periodically saves the internal buffer to the configured
    /// log file using the currently configured interval.
    ///
    /// Calling this method while the autosave thread is already running
    /// does not start another thread.
    pub fn start_autosave() {
        let _control = match AUTOSAVE_CONTROL.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        if let Some(handle) = logger.autosave_handle.take() {
            if !handle.is_finished() {
                logger.autosave_handle = Some(handle);
                return;
            }

            if let Err(err) = handle.join() {
                println!("Autosave thread panicked: {:?}", err);
            }
        }

        logger.autosave = true;
        logger.autosave_handle = Some(thread::spawn(|| {
            Logger::autosave_thread();
        }));
    }

    /// Stops the autosave thread and waits for it to finish.
    ///
    /// The thread completes its current execution cycle before terminating.
    pub fn stop_autosave() {
        let _control = match AUTOSAVE_CONTROL.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        logger.autosave = false;
        let handle = std::mem::take(&mut logger.autosave_handle);

        drop(logger);

        if let Some(handle) = handle {
            if let Err(err) = handle.join() {
                println!("Autosave thread panicked: {:?}", err);
            }
        }
    }

    /// Returns the global logger instance.
    ///
    /// Initialises the logger if it has not been created yet.
    fn get_instance() -> Arc<RwLock<Logger>> {
        LOGGER
            .get_or_init(|| {
                Arc::new(RwLock::new(Logger {
                    buffer: Vec::new(),
                    interval: Duration::from_secs(300),
                    autosave: false,
                    filename: "main.log".to_string(),
                    autosave_handle: None,
                    colored: false,
                }))
            })
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_format_info() {
        let result = Logger::log_format(
            "2026-12-28 22:29:54.574388",
            &LogLevel::Info,
            Some(&LogContent::Message(
                "Das hier ist eine Information.".to_string(),
            )),
            0,
            0,
            "src/main.rs",
            false,
        );

        assert_eq!(
            result,
            "2026-12-28 22:29:54.574388 [INFO] Das hier ist eine Information."
        );
    }

    #[test]
    fn test_log_format_colored() {
        let levels = [
            (LogLevel::Info, "\x1B[94mINFO\x1B[0m"),
            (LogLevel::Warning, "\x1B[93mWARN\x1B[0m"),
            (LogLevel::Error, "\x1B[91mERROR\x1B[0m"),
            (LogLevel::Debug, "\x1B[90mDEBUG\x1B[0m"),
            (LogLevel::Tracing, "\x1B[92mTRACE\x1B[0m"),
        ];

        for (level, expected_level) in levels {
            let result = Logger::log_format(
                "2026-12-28 22:29:54.574388",
                &level,
                Some(&LogContent::Message("Test".to_string())),
                0,
                0,
                "src/main.rs",
                true,
            );

            let expected = format!("2026-12-28 22:29:54.574388 [{}] Test", expected_level);

            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_log_format_without_color() {
        let levels = [
            (LogLevel::Info, "INFO"),
            (LogLevel::Warning, "WARN"),
            (LogLevel::Error, "ERROR"),
            (LogLevel::Debug, "DEBUG"),
            (LogLevel::Tracing, "TRACE"),
        ];

        for (level, expected_level) in levels {
            let result = Logger::log_format(
                "2026-12-28 22:29:54.574388",
                &level,
                Some(&LogContent::Message("Test".to_string())),
                0,
                0,
                "src/main.rs",
                false,
            );

            let expected = format!("2026-12-28 22:29:54.574388 [{}] Test", expected_level);

            assert_eq!(result, expected);
            assert!(!result.contains('\x1B'));
        }
    }
}
