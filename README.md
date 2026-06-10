# ⚡ Ethereum MEV Arbitrage Bot

A high-performance, headless Maximal Extractable Value (MEV) Arbitrage bot built in Rust. Designed for low-latency execution and zero-allocation math operations in the hot path.

## 🚀 Architecture Overview

This project is structured around four highly-optimized, distinct modules:

1. **Mempool Listener (`src/mempool.rs`)**
   - Establishes a fast, asynchronous WebSocket connection (`WsConnect`) to an Ethereum node.
   - Streams pending transactions directly into a Rust `Stream`, allowing the bot to analyze incoming data the millisecond it hits the network.

2. **State Manager (`src/state.rs`)**
   - Maintains a local, in-memory representation of Decentralized Exchange (DEX) liquidity pools (e.g., Uniswap V2).
   - Simulates trades using exact constant-product formulas (`x * y = k`).
   - *Why?* Calculating outputs locally saves hundreds of milliseconds compared to making standard RPC calls, guaranteeing a competitive edge in MEV races.

3. **Strategy Engine (`src/strategy.rs`)**
   - The algorithmic core. It continuously evaluates the pending transaction stream against our local state.
   - Simulates backruns and determines if a profitable arbitrage opportunity exists (`output > input + gas`).

4. **Execution Engine (`src/execution.rs`)**
   - Mocks the construction of Flashbots Bundles.
   - Wraps the target user transaction alongside our optimized arbitrage transaction, ensuring atomic execution (we either capture the profit, or the transaction reverts without costing gas).

## 🛠️ Built With

- **Rust:** Chosen for memory safety and zero-cost abstractions without garbage collection pauses.
- **[Alloy](https://github.com/alloy-rs):** The modern, high-performance successor to `ethers-rs`. It is the current industry standard for Rust Ethereum engineering.
- **Tokio:** For handling concurrent websocket streams securely across threads.

## ⚙️ Quick Start

1. Clone the repository.
2. Create a `.env` file in the root directory:
   ```env
   WSS_RPC_URL=wss://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY
   ```
3. Run the daemon:
   ```bash
   cargo run --release
   ```

## 🧠 Design Philosophy

This bot was deliberately designed as a **headless CLI daemon**. In High-Frequency Trading (HFT) and MEV, rendering Graphical User Interfaces (GUIs) or serving web dashboards introduces CPU overhead and latency. Raw speed is prioritized above all else, which is why state is wrapped in `Arc` for lock-free concurrency and all output is piped straight to the terminal.

---
*Disclaimer: This is a demonstration project built for architectural showcasing. Running this in production requires configuring real Flashbots relay endpoints, advanced smart contract routers, and extensive gas modeling.*
