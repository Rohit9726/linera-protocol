use alloy_primitives::Address;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Supported blockchain networks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Chain {
    Ethereum,
    EthereumArbitrum,
    EthereumOptimism,
    BnbSmartChain,
}

impl Chain {
    pub fn name(&self) -> &str {
        match self {
            Chain::Ethereum => "Ethereum",
            Chain::EthereumArbitrum => "Arbitrum",
            Chain::EthereumOptimism => "Optimism",
            Chain::BnbSmartChain => "BNB Smart Chain",
        }
    }

    pub fn chain_id(&self) -> u64 {
        match self {
            Chain::Ethereum => 1,
            Chain::EthereumArbitrum => 42161,
            Chain::EthereumOptimism => 10,
            Chain::BnbSmartChain => 56,
        }
    }
}

/// Token types supported by the platform
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenType {
    Native,
    Erc20 { contract_address: Address },
    Bep20 { contract_address: Address },
}

/// Transaction request from user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionRequest {
    pub from: Address,
    pub to: Address,
    pub amount: String,
    pub token: TokenType,
    pub chain: Chain,
    pub gas_limit: Option<u64>,
    pub max_priority_fee: Option<u64>,
}

/// Transaction status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionStatus {
    Pending,
    Confirmed { block_number: u64, confirmations: u32 },
    Failed { reason: String },
}

/// Transaction record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub request: TransactionRequest,
    pub status: TransactionStatus,
    pub timestamp: DateTime<Utc>,
    pub gas_used: Option<u64>,
    pub gas_price: Option<u64>,
    pub transaction_hash: Option<String>,
}

/// Gas price information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GasPrice {
    pub chain: Chain,
    pub base_fee: u64,
    pub priority_fee: u64,
    pub estimated_cost_usd: f64,
    pub timestamp: DateTime<Utc>,
}

/// Chain recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainRecommendation {
    pub recommended_chain: Chain,
    pub reason: String,
    pub estimated_savings_percent: f64,
    pub gas_comparison: Vec<GasPrice>,
}

/// Portfolio statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioStats {
    pub total_transactions: u64,
    pub total_volume_usd: f64,
    pub most_used_chain: Chain,
    pub average_transaction_size_usd: f64,
    pub monthly_change_percent: f64,
}

/// User behavioral pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehavioralPattern {
    pub pattern_type: String,
    pub description: String,
    pub frequency: String,
    pub confidence: f64,
}

/// Market alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketAlert {
    pub alert_type: AlertType,
    pub message: String,
    pub severity: AlertSeverity,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertType {
    PriceBreakout,
    GasSpike,
    NetworkCongestion,
    SecurityWarning,
    PortfolioThreshold,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
}

/// Security check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityCheck {
    pub address: Address,
    pub is_safe: bool,
    pub risk_score: u8,
    pub warnings: Vec<String>,
    pub scam_reports: u32,
}

/// User preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    pub default_chain: Option<Chain>,
    pub auto_optimize_gas: bool,
    pub high_value_threshold_usd: f64,
    pub alert_preferences: Vec<AlertType>,
    pub preferred_slippage_percent: f64,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            default_chain: None,
            auto_optimize_gas: true,
            high_value_threshold_usd: 1000.0,
            alert_preferences: vec![
                AlertType::SecurityWarning,
                AlertType::GasSpike,
                AlertType::PortfolioThreshold,
            ],
            preferred_slippage_percent: 0.5,
        }
    }
}

/// PIA response to user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PiaResponse {
    pub action: String,
    pub data: String,
    pub recommendation: Option<String>,
    pub confirmation_required: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chain_properties() {
        assert_eq!(Chain::Ethereum.name(), "Ethereum");
        assert_eq!(Chain::Ethereum.chain_id(), 1);
        assert_eq!(Chain::BnbSmartChain.chain_id(), 56);
    }

    #[test]
    fn test_default_preferences() {
        let prefs = UserPreferences::default();
        assert!(prefs.auto_optimize_gas);
        assert_eq!(prefs.high_value_threshold_usd, 1000.0);
        assert_eq!(prefs.alert_preferences.len(), 3);
    }
}
