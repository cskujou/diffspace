//! CLI commands and argument parsing

use crate::server;
use anyhow::Result;
use clap::Parser;
use std::net::SocketAddr;
use tracing::info;

/// CLI arguments for diffspace
#[derive(Parser, Debug)]
#[command(name = "diffspace")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "A local text and directory comparison tool with web UI")]
pub struct CliArgs {
    /// Paths to preload as spaces
    ///
    /// - 0 paths: Start GUI and let user manually select spaces
    /// - 1 path: Create Space A, wait for user to select Space B
    /// - 2+ paths: Use first two paths as Space A and Space B
    #[arg(value_name = "PATH")]
    pub paths: Vec<std::path::PathBuf>,

    /// Port to listen on
    #[arg(short, long, default_value = "8080")]
    pub port: u16,

    /// Host to bind to (use 0.0.0.0 to allow external access)
    #[arg(long, default_value = "127.0.0.1", value_name = "HOST")]
    pub host: String,

    /// Open browser automatically
    #[arg(
        short,
        long,
        default_value_t = true,
        num_args = 0..=1,
        default_missing_value = "true",
        value_parser = clap::builder::BoolishValueParser::new()
    )]
    pub open: bool,

    /// Enable verbose logging
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,
}

/// Run the application with the given CLI arguments
pub fn run(args: CliArgs) -> Result<()> {
    let addr = SocketAddr::new(args.host.parse()?, args.port);
    let preload_paths: Vec<_> = args.paths.to_vec();
    info!("Starting server at http://{}", addr);
    info!("Preload paths: {:?}", preload_paths);

    // Run the server (blocking)
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        server::run_server(addr, preload_paths, args.open).await;
    });

    Ok(())
}
