use std::io::Write;

use crate::format_bytes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Progress {
    pub label: String,
    pub done: u64,
    pub total: Option<u64>,
}

impl Progress {
    #[must_use]
    pub fn new(label: impl Into<String>, done: u64, total: Option<u64>) -> Self {
        Self {
            label: label.into(),
            done,
            total,
        }
    }
}

/// Sink for logs and progress. The CLI, future TUI/GUI, and tests can share
/// the same protocol implementations through this trait.
pub trait Reporter: Send + Sync {
    fn log(&self, level: LogLevel, message: &str);
    fn progress(&self, progress: &Progress);

    /// Terminates an indeterminate progress line.
    fn finish_progress(&self) {}

    /// Cooperative cancellation for operations that can abort safely between
    /// chunks (file transfers). Protocols that cannot stop safely ignore it.
    fn is_cancelled(&self) -> bool {
        false
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NullReporter;

impl Reporter for NullReporter {
    fn log(&self, _level: LogLevel, _message: &str) {}
    fn progress(&self, _progress: &Progress) {}
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ConsoleReporter;

impl Reporter for ConsoleReporter {
    fn log(&self, level: LogLevel, message: &str) {
        match level {
            LogLevel::Debug => {
                if std::env::var_os("DEVICEFORGE_DEBUG").is_some() {
                    eprintln!("[debug] {message}");
                }
            }
            LogLevel::Info => println!("{message}"),
            LogLevel::Warn => eprintln!("warning: {message}"),
            LogLevel::Error => eprintln!("error: {message}"),
        }
    }

    fn progress(&self, progress: &Progress) {
        let label: String = progress.label.chars().take(38).collect();
        let mut output = std::io::stdout().lock();

        match progress.total {
            Some(total) if total > 0 => {
                let percent = (progress.done.min(total) as f64 / total as f64) * 100.0;
                let _ = write!(
                    output,
                    "\r{label:<38} {percent:>6.1}%  {}/{}",
                    format_bytes(progress.done),
                    format_bytes(total)
                );
                if progress.done >= total {
                    let _ = writeln!(output);
                }
            }
            _ => {
                let _ = write!(output, "\r{label:<38} {}", format_bytes(progress.done));
            }
        }

        let _ = output.flush();
    }

    fn finish_progress(&self) {
        println!();
    }
}
