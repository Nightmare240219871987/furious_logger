
# Furious Logger

A lightweight, thread-safe logging library for Rust applications.

Furious Logger provides a simple logging interface with console output, buffered file logging and optional automatic saving.

The logger initializes itself on first use. No manual initialization is required.

## Features

- Simple API without manual initialization.
- Five log levels: Info, Warning, Error, Debug and Tracing.
- Console output.
- Buffered file logging.
- Support for standard Rust error objects.
- Automatic timestamps.
- Source location information for error entries.
- Thread-safe global logger instance.
- Configurable log file name.
- Optional periodic autosave.

## Installation

Add Furious Logger to your `Cargo.toml`:

```toml
[dependencies]
furious_logger = "0.1.0"
```

## Quick Start

Furious Logger is ready to use immediately.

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

Error entries include the source file, line and column from which the logger was called.

## File Logging

Log entries are stored in an internal buffer before being written to a file.

The default log file is:

`main.log`

To save the buffer manually:

```rust
Logger::save_buffer();
```

You can change the filename:

```rust
Logger::set_logfilename("application.log".to_string());
```

Existing file contents are preserved when new log entries are saved.

If a file operation fails, the buffered entries are restored so they can be saved again later.

## Optional Autosave

Automatic saving is an optional feature and is disabled by default.

The default autosave interval is 300 seconds (5 minutes).

To enable autosave:

```rust
Logger::set_interval(60);
Logger::start_autosave();
```

This configures an interval of 60 seconds.

The autosave thread performs a save when started and then repeats after each configured interval.

To stop autosave:

```rust
Logger::stop_autosave();
```

Stopping autosave waits for the current sleep cycle to finish. It does not force an additional final save. Use `Logger::save_buffer()` afterward if pending entries need to be written immediately.

Manual saving remains available independently of autosave.

## Default Configuration

| Setting | Default value |
|---|---|
| Log file | `main.log` |
| Autosave interval | 300 seconds |
| Autosave | Disabled |
| Initialization | Automatic |

No additional configuration is required to start logging.

## Thread Safety

Furious Logger uses a globally shared logger instance protected by synchronization primitives.

Multiple threads can access the logger safely.

File save operations are synchronized to prevent simultaneous writes from competing with each other.

## License

Furious Logger is dual-licensed under the terms of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

You may choose either license.
