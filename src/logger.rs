//! Logger module - structured logging with subject and event tracking

#[allow(dead_code)]
use tracing::{error, info, warn, Level};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Log subject - who or what is performing the action
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Subject {
    /// CLI command entry point
    Cli,
    /// HTTP server
    Server,
    /// Space management
    Space,
    /// Directory scanner
    Scanner,
    /// Directory comparator
    Comparator,
    /// File diff engine
    Diff,
    /// File reader
    FileReader,
    /// Frontend/UI
    Frontend,
}

/// Log event - what action is being performed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Event {
    /// Application started
    Startup,
    /// Application stopped
    Shutdown,
    /// Space created
    SpaceCreated,
    /// Space deleted
    SpaceDeleted,
    /// Directory scanned
    DirectoryScanned,
    /// Comparison started
    CompareStarted,
    /// Comparison completed
    CompareCompleted,
    /// File compared
    FileCompared,
    /// File read
    FileRead,
    /// HTTP request received
    RequestReceived,
    /// HTTP response sent
    ResponseSent,
    /// Error occurred
    Error,
    /// User action
    UserAction,
}

/// Initialize the logger with structured output
pub fn init_logger(verbose: bool) {
    let _level = if verbose { Level::DEBUG } else { Level::INFO };

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,diffspace=debug"));

    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .with_target(true)
                .with_thread_ids(true)
                .with_file(true)
                .with_line_number(true),
        )
        .init();
}

/// Log an event with subject information
pub fn log(subject: Subject, event: Event, message: &str) {
    info!(
        target: "diffspace",
        subject = ?subject,
        event = ?event,
        "{}"
    , message);
}

/// Log an error with subject information
pub fn log_error(
    subject: Subject,
    event: Event,
    message: &str,
    error: Option<&dyn std::error::Error>,
) {
    if let Some(e) = error {
        error!(
            target: "diffspace",
            subject = ?subject,
            event = ?event,
            error = %e,
            "{}"
        , message);
    } else {
        error!(
            target: "diffspace",
            subject = ?subject,
            event = ?event,
            "{}"
        , message);
    }
}

/// Log a warning with subject information
pub fn log_warn(subject: Subject, event: Event, message: &str) {
    warn!(
        target: "diffspace",
        subject = ?subject,
        event = ?event,
        "{}"
    , message);
}

/// Log debug info with subject information
pub fn log_debug(subject: Subject, event: Event, message: &str) {
    tracing::debug!(
        target: "diffspace",
        subject = ?subject,
        event = ?event,
        "{}"
    , message);
}

/// Convenience function to log server events
pub fn server(event: Event, message: &str) {
    log(Subject::Server, event, message);
}

/// Convenience function to log space events
pub fn space(event: Event, message: &str) {
    log(Subject::Space, event, message);
}

/// Convenience function to log scanner events
pub fn scanner(event: Event, message: &str) {
    log(Subject::Scanner, event, message);
}

/// Convenience function to log comparator events
pub fn comparator(event: Event, message: &str) {
    log(Subject::Comparator, event, message);
}

/// Convenience function to log diff events
pub fn diff(event: Event, message: &str) {
    log(Subject::Diff, event, message);
}

/// Convenience function to log file reader events
pub fn file_reader(event: Event, message: &str) {
    log(Subject::FileReader, event, message);
}
