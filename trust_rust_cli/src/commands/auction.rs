use eyre::Result;

use crate::cli::AuctionCommand;

pub async fn handle(command: AuctionCommand) -> Result<()> {
    match command {
        AuctionCommand::List => {
            println!("Auction listing: blockchain integration pending");
        }

        AuctionCommand::Inspect { id } => {
            println!("Auction #{id}: blockchain integration pending");
        }
    }

    Ok(())
}
