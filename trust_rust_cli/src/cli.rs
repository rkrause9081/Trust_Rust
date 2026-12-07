use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "trust", version, about = "T.R.U.S.T. auction protocol CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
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

#[derive(Debug, Subcommand)]
pub enum WalletCommand {
    /// Display the configured wallet address
    Address,

    /// Display the wallet's ETH balance
    Balance,
}

#[derive(Debug, Subcommand)]
pub enum AuctionCommand {
    /// List registered auctions
    List,

    /// Inspect one auction by ID
    Inspect { id: u64 },
}
