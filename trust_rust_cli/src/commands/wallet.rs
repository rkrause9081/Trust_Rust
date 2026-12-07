use eyre::Result;

use crate::cli::WalletCommand;

pub async fn handle(command: WalletCommand) -> Result<()> {
    match command {
        WalletCommand::Address => {
            println!("Wallet address: not configured yet");
        }

        WalletCommand::Balance => {
            println!("Wallet balance: blockchain integration pending");
        }
    }

    Ok(())
}
