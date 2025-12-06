//! Logging.

use super::*;

use std::sync::{LazyLock, Once, RwLock};

use colored::{ColoredString, Colorize};
pub use log::Level;

static LOGGER: LazyLock<Logger> = LazyLock::new(|| Logger::new());
static LOGGER_SETUP: Once = Once::new();

/// Sim logger.
struct Logger {
    options: RwLock<LoggerOptions>,
}

impl Logger {
    /// Create a new logger.
    fn new() -> Self {
        return Self {
            options: RwLock::new(LoggerOptions::new()),
        };
    }

    /// Get string for a level.
    fn get_level_string(&self, level: Level) -> &'static str {
        match level {
            Level::Trace => "TRC",
            Level::Debug => "DBG",
            Level::Info => "INF",
            Level::Warn => "WRN",
            Level::Error => "ERR",
        }
    }

    /// Get string for a level, ANSI colored.
    fn get_level_string_colored(&self, level: Level) -> ColoredString {
        let level = match level {
            Level::Trace => self.get_level_string(level).cyan(),
            Level::Debug => self.get_level_string(level).magenta(),
            Level::Info => self.get_level_string(level).blue(),
            Level::Warn => self.get_level_string(level).yellow(),
            Level::Error => self.get_level_string(level).red(),
        };
        level.bold()
    }

    // /// Check record w/ blocks.
    // fn is_record_blocked(&self, record: &Record) -> bool {
    //     // Get options.
    //     let options_res = self.options.read();
    //     if options_res.is_err() {
    //         return true;
    //     }
    //     let options = options_res.unwrap();
    //     // Check blocks.
    //     for block in options.blocks.iter() {
    //         if record
    //             .module_path()
    //             .unwrap_or("")
    //             .starts_with(block.as_str())
    //         {
    //             return true;
    //         }
    //     }
    //     return false;
    // }
}

impl log::Log for Logger {
    /// Check if log message w/ metadata can be logged.
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        // Return early if level is low
        if metadata.level() > log::max_level() {
            return false;
        }
        return true;
    }

    /// How logger logs the message.
    fn log(&self, record: &log::Record) {
        let module = record.module_path().unwrap_or("???");
        let prelude_len = module.len() + 7;
        print!(
            "{}::{}: ",
            self.get_level_string_colored(record.level()),
            record.module_path().unwrap_or(""),
        );
        for (i, line) in format!("{}", record.args()).split("\n").enumerate() {
            if line.is_empty() {
                continue;
            }
            if i > 0 {
                for _ in 0..prelude_len {
                    print!(" ");
                }
            }
            println!("{}", line);
        }
    }

    fn flush(&self) {}
}

struct LoggerOptions {
    /// File to log to.
    file: Option<std::fs::File>,
}

impl LoggerOptions {
    fn new() -> Self {
        // let log_file = std::fs::File::create("/tmp/pachisim.log")?;
        return Self { file: None };
    }

    // fn set_file(&mut self, file: impl AsRef<std::path::Path>) {
    //     todo!()
    // }
}

pub fn init() {
    LOGGER_SETUP.call_once(|| {
        log::set_logger(&*LOGGER).ok();
        log::set_max_level(log::LevelFilter::Info);
    });
}

pub fn init_test() {
    LOGGER_SETUP.call_once(|| {
        log::set_logger(&*LOGGER).ok();
        log::set_max_level(log::LevelFilter::Debug);
    });
}
