/*
 * main.rs
 *
 * Crate: trust_rust_cli
 * Project: T.R.U.S.T Auction Protocol
 *
 * Purpose:
 *     Serves as the asynchronous entry point for the
 *     T.R.U.S.T command-line application.
 *
 *     Provides terminal-based access to the decentralized
 *     auction and escrow protocol independently of the
 *     existing web frontend.
 *
 * Responsibilities:
 *     - Initialize the Tokio asynchronous runtime.
 *     - Parse command-line arguments using Clap.
 *     - Dispatch commands to their respective handlers.
 *     - Propagate errors returned by command handlers.
 *     - Coordinate the CLI application lifecycle.
 *
 * Non-Responsibilities:
 *     - Defining command-line argument structures.
 *     - Implementing individual command operations.
 *     - Establishing blockchain provider connections.
 *     - Constructing or executing blockchain transactions.
 *     - Implementing smart contract business logic.
 *
 * Architecture:
 *
 *              Terminal / User
 *                     ↓
 *                  main.rs
 *                     ↓
 *              cli.rs (Clap)
 *                     ↓
 *              Command Dispatch
 *                     ↓
 *              commands/.rs
 *                     ↓
 *              trust_rust_client
 *                     ↓
 *              Alloy / Ethereum
 *
 *     Blockchain integration is delegated to the command
 *     handlers and client library as development progresses.
 *
 */

mod cli;
mod commands;

use clap::Parser;
use eyre::Result;

use cli::{Cli, Commands};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Wallet { command } => {
            commands::wallet::handle(command).await?;
        }

        Commands::Auction { command } => {
            commands::auction::handle(command).await?;
        }
    }

    Ok(())
}
