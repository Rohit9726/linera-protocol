/*!
# Pigeon Chain AI Agent (PIA)

PIA (Pigeon Intelligence Agent) is the core AI of Pigeon Chain - a multi-chain Web3 transaction platform.

## Features

- **Transaction Execution**: Multi-chain support (ETH/ERC-20, BNB/BEP-20)
- **Chain Intelligence**: Gas optimization and routing
- **Portfolio Analytics**: Transaction history and behavioral patterns
- **Market Intelligence**: Real-time alerts and insights
- **Security**: Address validation and scam detection

## Example Usage

```rust
use pigeon_chain::{PigeonChain, types::*};
use alloy_primitives::Address;

// Initialize Pigeon Chain
let mut pigeon = PigeonChain::new();

// Create a transaction request
let request = TransactionRequest {
    from: Address::from([1u8; 20]),
    to: Address::from([2u8; 20]),
    amount: "1.0".to_string(),
    token: TokenType::Native,
    chain: Chain::Ethereum,
    gas_limit: None,
    max_priority_fee: None,
};

// Execute transaction
let response = pigeon.execute_transaction(request);
```
*/

pub mod chain_intelligence;
pub mod market_intelligence;
pub mod portfolio_analyzer;
pub mod security;
pub mod state;
pub mod transaction_executor;
pub mod types;

use alloy_primitives::Address;
use chain_intelligence::ChainIntelligence;
use market_intelligence::MarketIntelligence;
use portfolio_analyzer::PortfolioAnalyzer;
use security::SecurityModule;
use state::PigeonChainState;
use transaction_executor::TransactionExecutor;
use types::{PiaResponse, Transaction, TransactionRequest, UserPreferences};

/// Main Pigeon Chain application
#[derive(Debug, Clone)]
pub struct PigeonChain {
    state: PigeonChainState,
    executor: TransactionExecutor,
    intelligence: ChainIntelligence,
    security: SecurityModule,
    portfolio: PortfolioAnalyzer,
    market: MarketIntelligence,
}

impl PigeonChain {
    /// Create a new Pigeon Chain instance
    pub fn new() -> Self {
        Self {
            state: PigeonChainState::new(),
            executor: TransactionExecutor::new(),
            intelligence: ChainIntelligence::new(),
            security: SecurityModule::new(),
            portfolio: PortfolioAnalyzer::new(),
            market: MarketIntelligence::new(),
        }
    }

    /// Execute a transaction with full validation and intelligence
    pub fn execute_transaction(&mut self, request: TransactionRequest) -> PiaResponse {
        let security_result = self.security.validate_transaction(&request);
        
        if !security_result.is_safe {
            return PiaResponse {
                action: "Security Warning".to_string(),
                data: format!("Transaction blocked: {:?}", security_result.warnings),
                recommendation: Some("Review the security warnings before proceeding.".to_string()),
                confirmation_required: true,
            };
        }

        let recommendation = self.intelligence.recommend_chain(&request);
        if recommendation.estimated_savings_percent > 20.0 {
            return PiaResponse {
                action: "Chain Recommendation".to_string(),
                data: recommendation.reason.clone(),
                recommendation: Some(format!(
                    "Consider using {} to save {:.1}% on gas fees",
                    recommendation.recommended_chain.name(),
                    recommendation.estimated_savings_percent
                )),
                confirmation_required: true,
            };
        }

        match self.executor.prepare_transaction(request) {
            Ok(transaction) => {
                let response = self.executor.create_confirmation_response(&transaction, 2000.0);
                
                self.state.add_transaction(transaction);
                
                response
            }
            Err(e) => PiaResponse {
                action: "Transaction Error".to_string(),
                data: format!("Failed to prepare transaction: {}", e),
                recommendation: None,
                confirmation_required: false,
            },
        }
    }

    /// Add a wallet to track
    pub fn add_wallet(&mut self, address: Address) {
        self.state.add_wallet(address);
    }

    /// Get portfolio statistics
    pub fn get_portfolio_stats(&mut self) -> types::PortfolioStats {
        if let Some(stats) = &self.state.portfolio_stats {
            return stats.clone();
        }

        let stats = self.portfolio.analyze_portfolio(&self.state.transactions);
        self.state.portfolio_stats = Some(stats.clone());
        stats
    }

    /// Get behavioral patterns
    pub fn get_behavioral_patterns(&self) -> Vec<types::BehavioralPattern> {
        self.portfolio.detect_patterns(&self.state.transactions)
    }

    /// Get market insights
    pub fn get_market_insights(&self) -> Vec<String> {
        self.market.generate_market_insights()
    }

    /// Check address security
    pub fn check_address_security(&mut self, address: Address) -> types::SecurityCheck {
        if let Some(cached) = self.state.get_cached_security_check(&address) {
            return cached.clone();
        }

        let check = self.security.validate_address(&address);
        self.state.cache_security_check(address, check.clone());
        check
    }

    /// Get current gas prices
    pub fn get_gas_prices(&self) -> Vec<types::GasPrice> {
        self.intelligence.get_current_gas_prices()
    }

    /// Update user preferences
    pub fn update_preferences(&mut self, preferences: UserPreferences) {
        self.state.update_preferences(preferences);
    }

    /// Get pending transactions
    pub fn get_pending_transactions(&self) -> Vec<&Transaction> {
        self.state.pending_transactions()
    }

    /// Generate welcome message
    pub fn welcome_message(&self, user_name: &str) -> String {
        let pending = self.state.pending_transactions().len();
        
        if pending > 0 {
            format!(
                "Welcome back, {}! {} pending transaction{} need{} approval.",
                user_name,
                pending,
                if pending == 1 { "" } else { "s" },
                if pending == 1 { "s" } else { "" }
            )
        } else {
            format!("Welcome back, {}! Ready to assist with your transactions.", user_name)
        }
    }

    /// Get state reference
    pub fn state(&self) -> &PigeonChainState {
        &self.state
    }

    /// Get mutable state reference
    pub fn state_mut(&mut self) -> &mut PigeonChainState {
        &mut self.state
    }
}

impl Default for PigeonChain {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use types::{Chain, TokenType};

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
    fn test_new_pigeon_chain() {
        let pigeon = PigeonChain::new();
        assert_eq!(pigeon.state.total_transactions(), 0);
    }

    #[test]
    fn test_add_wallet() {
        let mut pigeon = PigeonChain::new();
        let address = Address::from([1u8; 20]);
        
        pigeon.add_wallet(address);
        assert_eq!(pigeon.state.tracked_wallets.len(), 1);
    }

    #[test]
    fn test_execute_transaction() {
        let mut pigeon = PigeonChain::new();
        let request = create_test_request();
        
        let response = pigeon.execute_transaction(request);
        assert!(!response.action.is_empty());
    }

    #[test]
    fn test_check_address_security() {
        let mut pigeon = PigeonChain::new();
        let address = Address::from([1u8; 20]);
        
        let check = pigeon.check_address_security(address);
        assert!(check.risk_score <= 100);
    }

    #[test]
    fn test_get_gas_prices() {
        let pigeon = PigeonChain::new();
        let prices = pigeon.get_gas_prices();
        
        assert!(!prices.is_empty());
    }

    #[test]
    fn test_welcome_message() {
        let pigeon = PigeonChain::new();
        let message = pigeon.welcome_message("Alex");
        
        assert!(message.contains("Alex"));
    }

    #[test]
    fn test_get_portfolio_stats() {
        let mut pigeon = PigeonChain::new();
        let stats = pigeon.get_portfolio_stats();
        
        assert_eq!(stats.total_transactions, 0);
    }

    #[test]
    fn test_get_market_insights() {
        let pigeon = PigeonChain::new();
        let insights = pigeon.get_market_insights();
        
        assert!(!insights.is_empty());
    }
}
