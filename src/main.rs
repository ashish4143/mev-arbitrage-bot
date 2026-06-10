mod mempool;
mod state;
mod strategy;
mod execution;

use dotenvy::dotenv;
use eyre::Result;
use std::env;
use std::sync::Arc;
use state::StateManager;
use execution::ExecutionEngine;
use alloy::primitives::U256;

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenv().ok();
    
    println!("Starting MEV Arbitrage Bot...");

    let ws_url = env::var("WSS_RPC_URL").expect("WSS_RPC_URL must be set in .env");

    // Initialize State Manager and mock a Uniswap pool
    let mut state_manager = StateManager::new();
    state_manager.update_pool(
        "0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc", // Example Uniswap V2 Pair address
        U256::from(2_000_000_000_000_000_000_000_u128), // Mock reserve0
        U256::from(6_000_000_000_000_000_000_000_u128), // Mock reserve1
    );

    let execution_engine = ExecutionEngine::new();

    // Wrap in Arc so they can be safely shared across the async mempool listener
    let state_manager = Arc::new(state_manager);
    let execution_engine = Arc::new(execution_engine);

    println!("Connecting to mempool...");
    // Start listening to the mempool
    mempool::listen_to_mempool(&ws_url, state_manager, execution_engine).await?;

    Ok(())
}
