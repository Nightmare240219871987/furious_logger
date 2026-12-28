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
static MUTEX: Mutex<()> = Mutex::new(());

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
        let _saveguard = match MUTEX.lock() {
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
                ));
                content.push('\n');
            }

            fs::write(&filename, content.as_bytes())?;

            Ok(())
        })();

        match result {
            Ok(()) => (),
            Err(err) => {
                println!("Logfile konnte nicht geschrieben werden. {err}");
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
    pub fn set_interval(interval_secs: u64) {
        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        logger.interval = Duration::from_secs(interval_secs);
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
    ) -> String {
        match log_content {
            Some(LogContent::Message(message)) => {
                format!("{} [{}] {}", timestamp, log_level.as_str(), message)
            }
            Some(LogContent::Error(err)) => {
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
            None => {
                format!(
                    "{} [{}] {}",
                    timestamp,
                    LogLevel::Error.as_str(),
                    "dem Logger wurde kein Inhalt mitgegeben."
                )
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
        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        if logger.autosave_handle.is_none() {
            logger.autosave = true;
            logger.autosave_handle = Some(thread::spawn(|| {
                Logger::autosave_thread();
            }));
        } else {
            let handle = std::mem::take(&mut logger.autosave_handle);
            drop(logger);
            if let Some(hnd) = handle {
                if hnd.is_finished() {
                    let res = hnd.join();
                    match res {
                        Ok(_) => (),
                        Err(err) => println!("der Autosave-Thread ist gepaniced : {:?}", err),
                    }
                    let logger = Logger::get_instance();
                    let mut logger = match logger.write() {
                        Ok(guard) => guard,
                        Err(_) => return,
                    };
                    logger.autosave = true;
                    logger.autosave_handle = Some(thread::spawn(|| {
                        Logger::autosave_thread();
                    }));
                } else {
                    let logger = Logger::get_instance();
                    let mut logger = match logger.write() {
                        Ok(guard) => guard,
                        Err(_) => return,
                    };
                    logger.autosave_handle = Some(hnd);
                }
            }
        }
    }

    /// Stops the autosave thread and waits for it to finish.
    ///
    /// The thread completes its current execution cycle before terminating.
    pub fn stop_autosave() {
        let logger = Logger::get_instance();
        let mut logger = match logger.write() {
            Ok(guard) => guard,
            Err(_) => return,
        };

        logger.autosave = false;
        let handle = std::mem::take(&mut logger.autosave_handle);
        drop(logger);
        let handle = match handle {
            Some(handle) => handle,
            None => return,
        };

        if let Err(err) = handle.join() {
            println!("Autosave-Thread ist abgestürzt: {:?}", err);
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
                }))
            })
            .clone()
    }
}
