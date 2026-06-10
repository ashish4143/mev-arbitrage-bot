use alloy::primitives::U256;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct PoolState {
    pub reserve0: U256,
    pub reserve1: U256,
}

impl PoolState {
    pub fn new(reserve0: U256, reserve1: U256) -> Self {
        Self { reserve0, reserve1 }
    }

    /// Calculate the output amount for a Uniswap V2 swap (constant product: x * y = k)
    /// Formula: dy = y * dx * 997 / (x * 1000 + dx * 997)
    pub fn get_amount_out(&self, amount_in: U256, zero_for_one: bool) -> Option<U256> {
        if amount_in.is_zero() || self.reserve0.is_zero() || self.reserve1.is_zero() {
            return None;
        }

        let (reserve_in, reserve_out) = if zero_for_one {
            (self.reserve0, self.reserve1)
        } else {
            (self.reserve1, self.reserve0)
        };

        let fee_multiplier = U256::from(997);
        let amount_in_with_fee = amount_in.checked_mul(fee_multiplier)?;
        let numerator = amount_in_with_fee.checked_mul(reserve_out)?;
        
        let reserve_in_scaled = reserve_in.checked_mul(U256::from(1000))?;
        let denominator = reserve_in_scaled.checked_add(amount_in_with_fee)?;

        if denominator.is_zero() {
            return None;
        }

        Some(numerator / denominator)
    }
}

pub struct StateManager {
    // Mapping from Pool Address string to PoolState
    pub pools: HashMap<String, PoolState>,
}

impl StateManager {
    pub fn new() -> Self {
        Self {
            pools: HashMap::new(),
        }
    }

    pub fn update_pool(&mut self, address: &str, reserve0: U256, reserve1: U256) {
        self.pools.insert(
            address.to_string(),
            PoolState::new(reserve0, reserve1),
        );
    }
}
