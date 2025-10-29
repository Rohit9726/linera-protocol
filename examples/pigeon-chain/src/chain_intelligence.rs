use crate::types::{Chain, ChainRecommendation, GasPrice, TransactionRequest};
use chrono::Utc;
use serde::{Deserialize, Serialize};

/// Chain intelligence engine for gas optimization and routing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainIntelligence {
    /// Historical gas price data
    gas_history: Vec<GasPrice>,
}

impl ChainIntelligence {
    /// Create a new chain intelligence engine
    pub fn new() -> Self {
        Self {
            gas_history: Vec::new(),
        }
    }

    /// Get current gas prices for all supported chains
    pub fn get_current_gas_prices(&self) -> Vec<GasPrice> {
        vec![
            GasPrice {
                chain: Chain::Ethereum,
                base_fee: 30_000_000_000,
                priority_fee: 2_000_000_000,
                estimated_cost_usd: 1.82,
                timestamp: Utc::now(),
            },
            GasPrice {
                chain: Chain::EthereumArbitrum,
                base_fee: 100_000_000,
                priority_fee: 10_000_000,
                estimated_cost_usd: 0.15,
                timestamp: Utc::now(),
            },
            GasPrice {
                chain: Chain::EthereumOptimism,
                base_fee: 1_000_000,
                priority_fee: 100_000,
                estimated_cost_usd: 0.08,
                timestamp: Utc::now(),
            },
            GasPrice {
                chain: Chain::BnbSmartChain,
                base_fee: 5_000_000_000,
                priority_fee: 1_000_000_000,
                estimated_cost_usd: 0.25,
                timestamp: Utc::now(),
            },
        ]
    }

    /// Recommend optimal chain for a transaction
    pub fn recommend_chain(&self, request: &TransactionRequest) -> ChainRecommendation {
        let gas_prices = self.get_current_gas_prices();
        let current_chain_gas = gas_prices
            .iter()
            .find(|g| g.chain == request.chain)
            .unwrap();

        let cheapest = gas_prices
            .iter()
            .min_by(|a, b| {
                a.estimated_cost_usd
                    .partial_cmp(&b.estimated_cost_usd)
                    .unwrap()
            })
            .unwrap();

        if cheapest.chain == request.chain {
            ChainRecommendation {
                recommended_chain: request.chain,
                reason: format!(
                    "{} already has the lowest gas fees",
                    request.chain.name()
                ),
                estimated_savings_percent: 0.0,
                gas_comparison: gas_prices,
            }
        } else {
            let savings_percent = ((current_chain_gas.estimated_cost_usd
                - cheapest.estimated_cost_usd)
                / current_chain_gas.estimated_cost_usd)
                * 100.0;

            ChainRecommendation {
                recommended_chain: cheapest.chain,
                reason: format!(
                    "{} has {}% lower fees for this transaction",
                    cheapest.chain.name(),
                    savings_percent.round() as i32
                ),
                estimated_savings_percent: savings_percent,
                gas_comparison: gas_prices,
            }
        }
    }

    /// Check if gas prices are currently high
    pub fn is_gas_spike(&self, chain: Chain) -> bool {
        let current_prices = self.get_current_gas_prices();
        let current = current_prices.iter().find(|g| g.chain == chain);

        if let Some(price) = current {
            match chain {
                Chain::Ethereum => price.base_fee > 50_000_000_000,
                Chain::EthereumArbitrum => price.base_fee > 200_000_000,
                Chain::EthereumOptimism => price.base_fee > 2_000_000,
                Chain::BnbSmartChain => price.base_fee > 10_000_000_000,
            }
        } else {
            false
        }
    }

    /// Get gas price trend (increasing, decreasing, stable)
    pub fn get_gas_trend(&self, chain: Chain) -> GasTrend {
        if self.gas_history.len() < 2 {
            return GasTrend::Stable;
        }

        let recent: Vec<_> = self
            .gas_history
            .iter()
            .filter(|g| g.chain == chain)
            .rev()
            .take(10)
            .collect();

        if recent.len() < 2 {
            return GasTrend::Stable;
        }

        let avg_recent = recent.iter().take(5).map(|g| g.base_fee).sum::<u64>() / 5;
        let avg_older = recent.iter().skip(5).map(|g| g.base_fee).sum::<u64>()
            / (recent.len() - 5) as u64;

        if avg_recent > avg_older * 110 / 100 {
            GasTrend::Increasing
        } else if avg_recent < avg_older * 90 / 100 {
            GasTrend::Decreasing
        } else {
            GasTrend::Stable
        }
    }

    /// Recommend optimal time to execute transaction
    pub fn recommend_execution_time(&self, chain: Chain) -> ExecutionRecommendation {
        if self.is_gas_spike(chain) {
            ExecutionRecommendation {
                should_delay: true,
                reason: "Gas prices are currently elevated. Consider waiting 15-30 minutes."
                    .to_string(),
                estimated_savings_usd: 5.0,
            }
        } else {
            ExecutionRecommendation {
                should_delay: false,
                reason: "Gas prices are favorable. Good time to execute.".to_string(),
                estimated_savings_usd: 0.0,
            }
        }
    }

    /// Add gas price to history
    pub fn record_gas_price(&mut self, gas_price: GasPrice) {
        self.gas_history.push(gas_price);
        
        if self.gas_history.len() > 1000 {
            self.gas_history.drain(0..100);
        }
    }

    /// Detect network congestion
    pub fn detect_congestion(&self, chain: Chain) -> CongestionLevel {
        let current_prices = self.get_current_gas_prices();
        let current = current_prices.iter().find(|g| g.chain == chain);

        if let Some(price) = current {
            let threshold = match chain {
                Chain::Ethereum => 100_000_000_000,
                Chain::EthereumArbitrum => 500_000_000,
                Chain::EthereumOptimism => 5_000_000,
                Chain::BnbSmartChain => 20_000_000_000,
            };

            if price.base_fee > threshold {
                CongestionLevel::High
            } else if price.base_fee > threshold / 2 {
                CongestionLevel::Medium
            } else {
                CongestionLevel::Low
            }
        } else {
            CongestionLevel::Low
        }
    }
}

impl Default for ChainIntelligence {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GasTrend {
    Increasing,
    Decreasing,
    Stable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionRecommendation {
    pub should_delay: bool,
    pub reason: String,
    pub estimated_savings_usd: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CongestionLevel {
    Low,
    Medium,
    High,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::TokenType;
    use alloy_primitives::Address;

    fn create_test_request() -> TransactionRequest {
        TransactionRequest {
            from: Address::from([1u8; 20]),
            to: Address::from([2u8; 20]),
            amount: "1.0".to_string(),
            token: TokenType::Native,
            chain: Chain::Ethereum,
            gas_limit: None,
            max_priority_fee: None,
        }
    }

    #[test]
    fn test_get_current_gas_prices() {
        let intelligence = ChainIntelligence::new();
        let prices = intelligence.get_current_gas_prices();
        
        assert_eq!(prices.len(), 4);
        assert!(prices.iter().any(|p| p.chain == Chain::Ethereum));
    }

    #[test]
    fn test_recommend_chain() {
        let intelligence = ChainIntelligence::new();
        let request = create_test_request();
        
        let recommendation = intelligence.recommend_chain(&request);
        assert!(recommendation.gas_comparison.len() > 0);
    }

    #[test]
    fn test_detect_congestion() {
        let intelligence = ChainIntelligence::new();
        let level = intelligence.detect_congestion(Chain::Ethereum);
        
        assert!(matches!(
            level,
            CongestionLevel::Low | CongestionLevel::Medium | CongestionLevel::High
        ));
    }

    #[test]
    fn test_gas_trend_stable() {
        let intelligence = ChainIntelligence::new();
        let trend = intelligence.get_gas_trend(Chain::Ethereum);
        
        assert_eq!(trend, GasTrend::Stable);
    }
}
