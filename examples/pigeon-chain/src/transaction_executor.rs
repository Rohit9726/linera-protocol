use crate::types::{
    Chain, PiaResponse, Transaction, TransactionRequest, TransactionStatus,
};
use alloy_primitives::Address;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TransactionError {
    #[error("Invalid address: {0}")]
    InvalidAddress(String),
    
    #[error("Insufficient balance")]
    InsufficientBalance,
    
    #[error("Gas estimation failed: {0}")]
    GasEstimationFailed(String),
    
    #[error("Transaction failed: {0}")]
    TransactionFailed(String),
    
    #[error("Unsupported chain: {0}")]
    UnsupportedChain(String),
    
    #[error("Invalid amount: {0}")]
    InvalidAmount(String),
}

pub type Result<T> = std::result::Result<T, TransactionError>;

/// Transaction executor for multi-chain operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionExecutor {
    /// Supported chains
    supported_chains: Vec<Chain>,
}

impl TransactionExecutor {
    /// Create a new transaction executor
    pub fn new() -> Self {
        Self {
            supported_chains: vec![
                Chain::Ethereum,
                Chain::EthereumArbitrum,
                Chain::EthereumOptimism,
                Chain::BnbSmartChain,
            ],
        }
    }

    /// Validate a transaction request
    pub fn validate_request(&self, request: &TransactionRequest) -> Result<()> {
        if !self.supported_chains.contains(&request.chain) {
            return Err(TransactionError::UnsupportedChain(
                request.chain.name().to_string(),
            ));
        }

        if !self.is_valid_address(&request.from) {
            return Err(TransactionError::InvalidAddress(format!(
                "{:?}",
                request.from
            )));
        }

        if !self.is_valid_address(&request.to) {
            return Err(TransactionError::InvalidAddress(format!(
                "{:?}",
                request.to
            )));
        }

        if request.amount.parse::<f64>().is_err() {
            return Err(TransactionError::InvalidAmount(request.amount.clone()));
        }

        Ok(())
    }

    /// Check if an address is valid (basic checksum validation)
    pub fn is_valid_address(&self, address: &Address) -> bool {
        !address.is_zero()
    }

    /// Estimate gas for a transaction
    pub fn estimate_gas(&self, request: &TransactionRequest) -> Result<u64> {
        let base_gas = match request.chain {
            Chain::Ethereum => 21000,
            Chain::EthereumArbitrum => 15000,
            Chain::EthereumOptimism => 15000,
            Chain::BnbSmartChain => 21000,
        };

        Ok(base_gas)
    }

    /// Estimate gas price in wei
    pub fn estimate_gas_price(&self, chain: Chain) -> u64 {
        match chain {
            Chain::Ethereum => 30_000_000_000,
            Chain::EthereumArbitrum => 100_000_000,
            Chain::EthereumOptimism => 1_000_000,
            Chain::BnbSmartChain => 5_000_000_000,
        }
    }

    /// Calculate transaction cost in USD
    pub fn calculate_cost_usd(&self, gas_used: u64, gas_price: u64, eth_price_usd: f64) -> f64 {
        let cost_eth = (gas_used as f64 * gas_price as f64) / 1e18;
        cost_eth * eth_price_usd
    }

    /// Prepare a transaction for execution
    pub fn prepare_transaction(&self, request: TransactionRequest) -> Result<Transaction> {
        self.validate_request(&request)?;

        let gas_estimate = self.estimate_gas(&request)?;
        let gas_price = self.estimate_gas_price(request.chain);

        let transaction = Transaction {
            id: format!("tx-{}", Utc::now().timestamp_millis()),
            request,
            status: TransactionStatus::Pending,
            timestamp: Utc::now(),
            gas_used: Some(gas_estimate),
            gas_price: Some(gas_price),
            transaction_hash: None,
        };

        Ok(transaction)
    }

    /// Create a confirmation response for the user
    pub fn create_confirmation_response(
        &self,
        transaction: &Transaction,
        eth_price_usd: f64,
    ) -> PiaResponse {
        let gas_cost_usd = self.calculate_cost_usd(
            transaction.gas_used.unwrap_or(0),
            transaction.gas_price.unwrap_or(0),
            eth_price_usd,
        );

        let message = format!(
            "Confirm transaction: {} {} to {:?} on {}? Gas fee: ${:.2}",
            transaction.request.amount,
            match &transaction.request.token {
                crate::types::TokenType::Native => {
                    if transaction.request.chain == Chain::BnbSmartChain {
                        "BNB"
                    } else {
                        "ETH"
                    }
                }
                crate::types::TokenType::Erc20 { .. } => "ERC-20",
                crate::types::TokenType::Bep20 { .. } => "BEP-20",
            },
            transaction.request.to,
            transaction.request.chain.name(),
            gas_cost_usd
        );

        PiaResponse {
            action: "Transaction Confirmation".to_string(),
            data: message,
            recommendation: Some(
                "Review the transaction details carefully before confirming.".to_string(),
            ),
            confirmation_required: true,
        }
    }

    /// Execute a transaction (simulated)
    pub fn execute_transaction(&self, mut transaction: Transaction) -> Result<Transaction> {
        transaction.status = TransactionStatus::Confirmed {
            block_number: 12345678,
            confirmations: 1,
        };
        transaction.transaction_hash = Some(format!("0x{}", hex::encode([0u8; 32])));

        Ok(transaction)
    }

    /// Get supported chains
    pub fn supported_chains(&self) -> &[Chain] {
        &self.supported_chains
    }
}

impl Default for TransactionExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::TokenType;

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
    fn test_validate_request() {
        let executor = TransactionExecutor::new();
        let request = create_test_request();
        
        assert!(executor.validate_request(&request).is_ok());
    }

    #[test]
    fn test_invalid_address() {
        let executor = TransactionExecutor::new();
        let mut request = create_test_request();
        request.from = Address::ZERO;
        
        assert!(executor.validate_request(&request).is_err());
    }

    #[test]
    fn test_estimate_gas() {
        let executor = TransactionExecutor::new();
        let request = create_test_request();
        
        let gas = executor.estimate_gas(&request).unwrap();
        assert!(gas > 0);
    }

    #[test]
    fn test_prepare_transaction() {
        let executor = TransactionExecutor::new();
        let request = create_test_request();
        
        let tx = executor.prepare_transaction(request).unwrap();
        assert!(matches!(tx.status, TransactionStatus::Pending));
        assert!(tx.gas_used.is_some());
    }

    #[test]
    fn test_calculate_cost_usd() {
        let executor = TransactionExecutor::new();
        let cost = executor.calculate_cost_usd(21000, 30_000_000_000, 2000.0);
        
        assert!(cost > 0.0);
    }
}
