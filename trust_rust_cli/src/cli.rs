/*
 * cli.rs
 *
 * Purpose:
 *     Defines the command-line interface structure and
 *     supported arguments for the T.R.U.S.T CLI.
 *
 * Responsibilities:
 *     - Define the root CLI argument structure.
 *     - Organize commands into functional categories.
 *     - Define subcommands and their associated arguments.
 *     - Provide typed command representations.
 *     - Generate help and version information through Clap.
 *
 * Non-Responsibilities:
 *     - Executing parsed commands.
 *     - Performing blockchain operations.
 *     - Managing application configuration.
 *     - Formatting blockchain query results.
 *
 * Architecture:
 *
 *          Command-Line Arguments
 *                     ↓
 *               Clap Parser
 *                     ↓
 *               Cli Structure
 *                     ↓
 *               Commands Enum
 *                     ↓
 *           Command-Specific Enums
 *                     ↓
 *              main.rs Dispatch
 */
use clap::{Parser, Subcommand, ValueEnum};
use trust_rust_client::WalletRole;

#[derive(Debug, Parser)]
#[command(name = "trust", version, about = "T.R.U.S.T. auction protocol CLI")]
/* -------------------------------------------------------------------------- */
/*                           Root CLI Structure                               */
/* -------------------------------------------------------------------------- */
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
/* -------------------------------------------------------------------------- */
/*                            Command Categories                              */
/* -------------------------------------------------------------------------- */
pub enum Commands {
    /// Inspect the configured wallet
    Wallet {
        #[command(subcommand)]
        command: WalletCommand,
    },

    /// Explore and manage auctions
    Auction {
        #[command(subcommand)]
        command: AuctionCommand,
    },
}
/* -------------------------------------------------------------------------- */
/*                              Wallet Roles                                  */
/* -------------------------------------------------------------------------- */

/**
 * Represents the wallet roles accepted through
 * command-line arguments.
 */
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliWalletRole {
    Seller,
    Bidder,
}

impl From<CliWalletRole> for WalletRole {
    fn from(role: CliWalletRole) -> Self {
        match role {
            CliWalletRole::Seller => WalletRole::Seller,
            CliWalletRole::Bidder => WalletRole::Bidder,
        }
    }
}

/* -------------------------------------------------------------------------- */
/*                             Wallet Commands                                */
/* -------------------------------------------------------------------------- */

#[derive(Debug, Subcommand)]
pub enum WalletCommand {
    /// Display the configured wallet address
    Address {
        /// Configured wallet role
        #[arg(long, value_enum)]
        role: CliWalletRole,
    },

    /// Display the wallet's ETH balance
    Balance {
        /// Configured wallet role
        #[arg(long, value_enum)]
        role: CliWalletRole,
    },
}
#[derive(Debug, Subcommand)]
/* -------------------------------------------------------------------------- */
/*                            Auction Commands                                */
/* -------------------------------------------------------------------------- */
pub enum AuctionCommand {
    /// List registered auctions
    List,

    /// Inspect one auction by ID
    Inspect { id: u64 },
}
