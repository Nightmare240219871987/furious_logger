use crate::{log_content::LogContent, log_level::LogLevel};

pub struct LogMessage {
    pub timestamp: String,
    pub log_level: LogLevel,
    pub log_content: Option<LogContent>,
    pub line: u32,
    pub column: u32,
    pub file: String,
}
