/*
 * wallet.rs
 *
 * Purpose:
 *     Provides reusable Ethereum wallet operations
 *     for applications using the trust_rust_client library.
 *
 * Responsibilities:
 *     - Represent supported wallet roles
 *     - Resolve configured Ethereum wallet addresses
 *     - Retrieve native currency balances through RPC
 *
 * Non-Responsibilities:
 *     - CLI argument parsing
 *     - User-facing output formatting
 *     - Private key storage and management
 *     - Transaction signing
 *     - Auction and escrow state management
 *
 * Architecture:
 *
 *         External Applications
 *                  ↓
 *              wallet.rs
 *                  ↓
 *     config.rs / auction_loader.rs
 *                  ↓
 *          Ethereum RPC Node
 *
 * Current Implementation:
 *     Supports typed wallet roles, configured Ethereum
 *     address resolution, and address validation.
 *
 *     Provides asynchronous native currency balance
 *     retrieval through an Ethereum RPC provider.
 *
 *     Balances are returned as exact U256 wei values.
 *
 *     Private key management and transaction signing
 *     are not currently implemented.
 */

use alloy::{
    primitives::{Address, U256},
    providers::Provider,
};

use eyre::Result;

use crate::{
    auction_loader::{connect_provider, parse_address},
    config::{get_bidder_address, get_rpc_url, get_seller_address},
};

/* -------------------------------------------------------------------------- */
/*                                Wallet Types                                */
/* -------------------------------------------------------------------------- */

/**
 * Represents the supported wallet roles
 * within the auction protocol client.
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalletRole {
    Seller,
    Bidder,
}

/* -------------------------------------------------------------------------- */
/*                             Address Operations                             */
/* -------------------------------------------------------------------------- */

/**
 * Retrieves and validates the configured Ethereum
 * wallet address for the specified wallet role.
 *
 * # Arguments
 *
 * * `role` - The wallet role to resolve.
 *
 * # Returns
 *
 * The configured wallet address as an Alloy `Address`.
 *
 * # Errors
 *
 * Returns an error if the required environment variable
 * is missing or the configured address is invalid.
 */
pub fn get_wallet_address(role: WalletRole) -> Result<Address> {
    let address = match role {
        WalletRole::Seller => get_seller_address()?,
        WalletRole::Bidder => get_bidder_address()?,
    };

    parse_address(&address)
}

/* -------------------------------------------------------------------------- */
/*                             Balance Operations                             */
/* -------------------------------------------------------------------------- */

/**
 * Retrieves the native Ethereum balance of the
 * configured wallet for the specified role.
 *
 * # Arguments
 *
 * * `role` - The wallet role whose balance is requested.
 *
 * # Returns
 *
 * The wallet balance in wei as an Alloy `U256`.
 *
 * # Errors
 *
 * Returns an error if:
 *     - Required configuration is missing.
 *     - The configured wallet address is invalid.
 *     - Provider initialization fails.
 *     - The RPC balance request fails.
 */
pub async fn get_wallet_balance(role: WalletRole) -> Result<U256> {
    let address = get_wallet_address(role)?;

    let rpc_url = get_rpc_url()?;

    let provider = connect_provider(&rpc_url).await?;

    let balance = provider.get_balance(address).await?;

    Ok(balance)
}
