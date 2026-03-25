//! Diffspace - A local text and directory comparison tool with web UI

#![warn(clippy::all, clippy::pedantic)]

mod commands;
mod comparator;
mod diff;
mod file_reader;
mod logger;
mod scanner;
mod server;
mod space;

use anyhow::Result;
use clap::Parser;
use commands::CliArgs;
use logger::{init_logger, Event, Subject};

fn main() -> Result<()> {
    // Initialize logging
    init_logger(false);

    logger::log(
        Subject::Cli,
        Event::Startup,
        &format!("Starting Diffspace v{}", env!("CARGO_PKG_VERSION")),
    );

    // Parse CLI arguments
    let args = CliArgs::parse();

    // Run the application
    commands::run(args)?;

    logger::log(Subject::Cli, Event::Shutdown, "Application shutdown");

    Ok(())
}
