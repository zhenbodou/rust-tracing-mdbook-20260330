//! Minimal tracing setup: console + rolling file logs.
//!
//! Environment variables:
//! - `RUST_LOG=info`
//! - `LOG_DIR=./logs`
//! - `LOG_FILE_PREFIX=tracing-production-app`
//! - `LOG_FILE_ROTATION=minutely|hourly|daily|never`
//! - `LOG_MAX_FILES=14`

use std::{env, fs, path::PathBuf, str::FromStr};

use anyhow::{Context, Result};
use tracing_appender::{
    non_blocking::{NonBlocking, NonBlockingBuilder, WorkerGuard},
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{
    EnvFilter,
    fmt::{self, time::UtcTime},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

#[derive(Debug)]
pub struct LoggingGuard {
    _file_guard: WorkerGuard,
}

#[derive(Debug, Clone)]
pub struct LoggingConfig {
    pub filter: String,
    pub log_dir: PathBuf,
    pub file_name_prefix: String,
    pub file_rotation: LogRotation,
    pub max_log_files: usize,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self::from_env()
    }
}

impl LoggingConfig {
    pub fn from_env() -> Self {
        Self {
            filter: env_string("RUST_LOG").unwrap_or_else(|| "info".to_string()),
            log_dir: env_string("LOG_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("logs")),
            file_name_prefix: env_string("LOG_FILE_PREFIX")
                .unwrap_or_else(|| env!("CARGO_PKG_NAME").to_string()),
            file_rotation: env_string("LOG_FILE_ROTATION")
                .and_then(|value| LogRotation::from_str(&value).ok())
                .unwrap_or(LogRotation::Daily),
            max_log_files: env_usize("LOG_MAX_FILES", 14),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum LogRotation {
    Minutely,
    Hourly,
    Daily,
    Never,
}

impl LogRotation {
    fn into_rotation(self) -> Rotation {
        match self {
            Self::Minutely => Rotation::MINUTELY,
            Self::Hourly => Rotation::HOURLY,
            Self::Daily => Rotation::DAILY,
            Self::Never => Rotation::NEVER,
        }
    }
}

impl FromStr for LogRotation {
    type Err = ();

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value {
            "minutely" => Ok(Self::Minutely),
            "hourly" => Ok(Self::Hourly),
            "daily" => Ok(Self::Daily),
            "never" => Ok(Self::Never),
            _ => Err(()),
        }
    }
}

pub fn init_with_config(config: LoggingConfig) -> Result<LoggingGuard> {
    let env_filter = EnvFilter::try_new(&config.filter)
        .with_context(|| format!("invalid RUST_LOG filter: {}", config.filter))?;

    let (file_writer, file_guard) = build_file_writer(&config)?;

    let console_layer = fmt::layer()
        .compact()
        .with_writer(std::io::stderr)
        .with_timer(UtcTime::rfc_3339())
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .with_thread_names(true);

    let file_layer = fmt::layer()
        .json()
        .with_writer(file_writer)
        .with_timer(UtcTime::rfc_3339())
        .with_target(true)
        .with_thread_ids(true)
        .with_thread_names(true)
        .with_current_span(true)
        .with_span_list(true)
        .flatten_event(true);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(console_layer)
        .with(file_layer)
        .try_init()
        .context("failed to initialize tracing subscriber")?;

    Ok(LoggingGuard {
        _file_guard: file_guard,
    })
}

fn build_file_writer(config: &LoggingConfig) -> Result<(NonBlocking, WorkerGuard)> {
    fs::create_dir_all(&config.log_dir).with_context(|| {
        format!(
            "failed to create log directory: {}",
            config.log_dir.display()
        )
    })?;

    let file_appender = RollingFileAppender::builder()
        .rotation(config.file_rotation.into_rotation())
        .filename_prefix(config.file_name_prefix.clone())
        .filename_suffix("log")
        .max_log_files(config.max_log_files)
        .build(&config.log_dir)
        .with_context(|| {
            format!(
                "failed to initialize file logger in {}",
                config.log_dir.display()
            )
        })?;

    Ok(NonBlockingBuilder::default()
        .lossy(false)
        .thread_name("tracing-log-writer")
        .buffered_lines_limit(20_000)
        .finish(file_appender))
}

fn env_string(key: &str) -> Option<String> {
    env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn env_usize(key: &str, default: usize) -> usize {
    env_string(key)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default)
}
