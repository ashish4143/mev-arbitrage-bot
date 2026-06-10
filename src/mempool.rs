use alloy::{
    providers::{Provider, ProviderBuilder, WsConnect},
};
use eyre::Result;
use futures_util::StreamExt;
use std::sync::Arc;

use crate::state::StateManager;
use crate::strategy::StrategyEngine;
use crate::execution::ExecutionEngine;

pub async fn listen_to_mempool(
    ws_url: &str,
    state: Arc<StateManager>,
    execution: Arc<ExecutionEngine>,
) -> Result<()> {
    // Connect to the WebSocket provider
    let ws = WsConnect::new(ws_url);
    let provider = ProviderBuilder::new().connect_ws(ws).await?;

    println!("Successfully connected to WebSocket.");

    // Subscribe to pending transactions
    let sub = provider.subscribe_pending_transactions().await?;
    let mut stream = sub.into_stream();

    println!("Listening for pending transactions...");

    while let Some(tx_hash) = stream.next().await {
        let tx_hash_str = format!("{:?}", tx_hash);
        
        // In a real bot, we'd fetch the full tx body here to simulate it.
        // For demonstration, we just trigger the strategy engine directly.
        if let Some(opportunity) = StrategyEngine::detect_arbitrage(&state, &tx_hash_str) {
            println!("\n[MEMPOOL] Target TX: {}", tx_hash_str);
            println!("[STRATEGY] >> Arbitrage Opportunity Detected! <<");
            
            // Execute the opportunity (send Flashbots bundle)
            execution.submit_bundle(&tx_hash_str, &opportunity).await;
        }
    }

    Ok(())
}
