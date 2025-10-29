use crate::types::{
    BehavioralPattern, MarketAlert, PortfolioStats, SecurityCheck, Transaction,
    UserPreferences,
};
use alloy_primitives::Address;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Application state for Pigeon Chain
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PigeonChainState {
    /// User wallet addresses tracked by the system
    pub tracked_wallets: Vec<Address>,
    
    /// Transaction history
    pub transactions: Vec<Transaction>,
    
    /// User preferences
    pub preferences: UserPreferences,
    
    /// Portfolio statistics cache
    pub portfolio_stats: Option<PortfolioStats>,
    
    /// Behavioral patterns detected
    pub behavioral_patterns: Vec<BehavioralPattern>,
    
    /// Active market alerts
    pub active_alerts: Vec<MarketAlert>,
    
    /// Security check cache (address -> check result)
    pub security_cache: HashMap<String, SecurityCheck>,
    
    /// Gas price history for analysis
    pub gas_price_history: Vec<(i64, u64)>,
}

impl PigeonChainState {
    /// Create a new state instance
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a wallet to track
    pub fn add_wallet(&mut self, address: Address) {
        if !self.tracked_wallets.contains(&address) {
            self.tracked_wallets.push(address);
        }
    }

    /// Add a transaction to history
    pub fn add_transaction(&mut self, transaction: Transaction) {
        self.transactions.push(transaction);
        self.portfolio_stats = None;
    }

    /// Get transactions for a specific address
    pub fn get_transactions_for_address(&self, address: &Address) -> Vec<&Transaction> {
        self.transactions
            .iter()
            .filter(|tx| &tx.request.from == address || &tx.request.to == address)
            .collect()
    }

    /// Update user preferences
    pub fn update_preferences(&mut self, preferences: UserPreferences) {
        self.preferences = preferences;
    }

    /// Add a market alert
    pub fn add_alert(&mut self, alert: MarketAlert) {
        self.active_alerts.push(alert);
    }

    /// Clear old alerts (older than 24 hours)
    pub fn clear_old_alerts(&mut self) {
        let now = chrono::Utc::now();
        self.active_alerts.retain(|alert| {
            now.signed_duration_since(alert.timestamp).num_hours() < 24
        });
    }

    /// Cache security check result
    pub fn cache_security_check(&mut self, address: Address, check: SecurityCheck) {
        self.security_cache.insert(format!("{:?}", address), check);
    }

    /// Get cached security check
    pub fn get_cached_security_check(&self, address: &Address) -> Option<&SecurityCheck> {
        self.security_cache.get(&format!("{:?}", address))
    }

    /// Add behavioral pattern
    pub fn add_behavioral_pattern(&mut self, pattern: BehavioralPattern) {
        if !self
            .behavioral_patterns
            .iter()
            .any(|p| p.pattern_type == pattern.pattern_type)
        {
            self.behavioral_patterns.push(pattern);
        }
    }

    /// Get total transaction count
    pub fn total_transactions(&self) -> usize {
        self.transactions.len()
    }

    /// Get pending transactions
    pub fn pending_transactions(&self) -> Vec<&Transaction> {
        self.transactions
            .iter()
            .filter(|tx| matches!(tx.status, crate::types::TransactionStatus::Pending))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Chain, TokenType, TransactionRequest, TransactionStatus};
    use chrono::Utc;

    fn create_test_address() -> Address {
        Address::from([0u8; 20])
    }

    fn create_test_transaction() -> Transaction {
        Transaction {
            id: "test-tx-1".to_string(),
            request: TransactionRequest {
                from: create_test_address(),
                to: create_test_address(),
                amount: "1.0".to_string(),
                token: TokenType::Native,
                chain: Chain::Ethereum,
                gas_limit: None,
                max_priority_fee: None,
            },
            status: TransactionStatus::Pending,
            timestamp: Utc::now(),
            gas_used: None,
            gas_price: None,
            transaction_hash: None,
        }
    }

    #[test]
    fn test_add_wallet() {
        let mut state = PigeonChainState::new();
        let address = create_test_address();
        
        state.add_wallet(address);
        assert_eq!(state.tracked_wallets.len(), 1);
        
        state.add_wallet(address);
        assert_eq!(state.tracked_wallets.len(), 1);
    }

    #[test]
    fn test_add_transaction() {
        let mut state = PigeonChainState::new();
        let tx = create_test_transaction();
        
        state.add_transaction(tx);
        assert_eq!(state.total_transactions(), 1);
    }

    #[test]
    fn test_pending_transactions() {
        let mut state = PigeonChainState::new();
        let tx = create_test_transaction();
        
        state.add_transaction(tx);
        let pending = state.pending_transactions();
        assert_eq!(pending.len(), 1);
    }
}
