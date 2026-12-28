# Furious Logger

A lightweight, thread-safe logging library for Rust applications.

Furious Logger provides a simple logging interface with console output, buffered file logging and optional automatic saving. The logger initializes itself on first use, so no manual initialization or configuration is required.

## Features

- **Simple API:** Start logging immediately without manual initialization.
- **Multiple log levels:** Info, Warning, Error, Debug and Tracing.
- **Console output:** Log entries are printed directly to the console.
- **Buffered file logging:** Log entries are stored temporarily and can be written to a file.
- **Error logging:** Supports standard Rust error objects.
- **Automatic timestamps:** Every log entry receives a timestamp.
- **Source location:** Error entries include the source file, line and column.
- **Thread-safe:** Shared logger instance with synchronized access.
- **Optional autosave:** Automatically saves buffered entries at configurable intervals.

## Installation

Add Furious Logger to your `Cargo.toml`:

```toml
[dependencies]
furious_logger = "0.1.0"
```

## Quick Start

Furious Logger is ready to use immediately. No initialization is necessary.

```rust
use furious_logger::{LogContent, LogLevel, Logger};

fn main() {
    Logger::log(
        LogLevel::Info,
        Some(LogContent::Message(
            "Application started".to_string()
        )),
    );

    Logger::save_buffer();
}
```

Log entries are printed to the console and stored in the internal buffer.

Calling `Logger::save_buffer()` writes the buffered entries to the configured log file.

## Log Levels

Furious Logger provides five log levels:

| Level | Description |
|---|---|
| `Info` | General information about application execution. |
| `Warning` | Indicates a potentially problematic situation. |
| `Error` | Reports an error or failure. |
| `Debug` | Provides debugging information. |
| `Tracing` | Provides detailed execution information. |

Example:

```rust
Logger::log(
    LogLevel::Warning,
    Some(LogContent::Message(
        "Configuration file is missing".to_string()
    )),
);
```

## Error Logging

Furious Logger supports standard Rust error objects through `LogContent::Error`.

```rust
use furious_logger::{LogContent, LogLevel, Logger};
use std::io;

fn main() {
    let error = io::Error::other("File could not be opened");

    Logger::log(
        LogLevel::Error,
        Some(LogContent::Error(Box::new(error))),
    );
}
```

Error entries include the source code location from which `Logger::log()` was called.

## File Logging

Log entries are stored in an internal buffer before being written to a file.

To save the buffer manually:

```rust
Logger::save_buffer();
```

The default log file is:

```text
main.log
```

You can change the filename:

```rust
Logger::set_logfilename("application.log".to_string());
```

Existing file contents are preserved when new log entries are saved.

If a file operation fails, the buffered entries are restored so they can be saved again later.

## Optional Autosave

Automatic saving is an optional feature.

The default autosave interval is 300 seconds (5 minutes), but autosave is disabled by default.

To enable autosave:

```rust
Logger::set_interval(60);
Logger::start_autosave();
```

This example configures an interval of 60 seconds.

To stop autosave:

```rust
Logger::stop_autosave();
```

The autosave thread waits for its current execution cycle to finish before terminating.

Manual saving through `Logger::save_buffer()` remains available independently of autosave.

## Default Configuration

The logger is automatically initialized on first use with the following settings:

| Setting | Default value |
|---|---|
| Log file | `main.log` |
| Autosave interval | 300 seconds |
| Autosave | Disabled |
| Initialization | Automatic |

No additional configuration is required to start logging.

## Thread Safety

Furious Logger uses a globally shared logger instance protected by synchronization primitives.

This allows multiple threads to access the logger safely.

File save operations are synchronized to prevent simultaneous writes from competing with each other.

## License

This project is licensed under the terms of the license specified in the repository.

See the `LICENSE-MIT` and `LICENSE-APACHE` file for details.