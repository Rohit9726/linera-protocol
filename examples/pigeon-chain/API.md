# Pigeon Chain API Documentation

## Overview

This document provides comprehensive API documentation for the Pigeon Chain AI Agent (PIA).

## Main API: `PigeonChain`

### Initialization

```rust
use pigeon_chain::PigeonChain;

let mut pigeon = PigeonChain::new();
```

### Transaction Management

#### `execute_transaction`

Execute a transaction with full validation and intelligence.

```rust
pub fn execute_transaction(&mut self, request: TransactionRequest) -> PiaResponse
```

**Parameters:**
- `request`: Transaction request containing from, to, amount, token, and chain

**Returns:**
- `PiaResponse`: Response with action, data, recommendation, and confirmation requirement

**Example:**
```rust
use pigeon_chain::types::{TransactionRequest, Chain, TokenType};
use alloy_primitives::Address;

let request = TransactionRequest {
    from: Address::from([1u8; 20]),
    to: Address::from([2u8; 20]),
    amount: "1.0".to_string(),
    token: TokenType::Native,
    chain: Chain::Ethereum,
    gas_limit: None,
    max_priority_fee: None,
};

let response = pigeon.execute_transaction(request);
println!("{}", response.data);
```

#### `get_pending_transactions`

Get all pending transactions.

```rust
pub fn get_pending_transactions(&self) -> Vec<&Transaction>
```

**Returns:**
- Vector of references to pending transactions

### Wallet Management

#### `add_wallet`

Add a wallet address to track.

```rust
pub fn add_wallet(&mut self, address: Address)
```

**Parameters:**
- `address`: Wallet address to track

**Example:**
```rust
use alloy_primitives::Address;

let wallet = Address::from([1u8; 20]);
pigeon.add_wallet(wallet);
```

### Portfolio Analytics

#### `get_portfolio_stats`

Get comprehensive portfolio statistics.

```rust
pub fn get_portfolio_stats(&mut self) -> PortfolioStats
```

**Returns:**
- `PortfolioStats`: Statistics including total transactions, volume, most used chain, etc.

**Example:**
```rust
let stats = pigeon.get_portfolio_stats();
println!("Total transactions: {}", stats.total_transactions);
println!("Total volume: ${:.2}", stats.total_volume_usd);
println!("Most used chain: {}", stats.most_used_chain.name());
```

#### `get_behavioral_patterns`

Detect behavioral patterns in transaction history.

```rust
pub fn get_behavioral_patterns(&self) -> Vec<BehavioralPattern>
```

**Returns:**
- Vector of detected behavioral patterns

**Example:**
```rust
let patterns = pigeon.get_behavioral_patterns();
for pattern in patterns {
    println!("{}: {}", pattern.pattern_type, pattern.description);
}
```

### Security

#### `check_address_security`

Validate an address and check for security issues.

```rust
pub fn check_address_security(&mut self, address: Address) -> SecurityCheck
```

**Parameters:**
- `address`: Address to validate

**Returns:**
- `SecurityCheck`: Security check result with risk score and warnings

**Example:**
```rust
let check = pigeon.check_address_security(recipient_address);
if !check.is_safe {
    println!("⚠️ Warning: Risk score {}", check.risk_score);
    for warning in check.warnings {
        println!("  - {}", warning);
    }
}
```

### Market Intelligence

#### `get_market_insights`

Get current market insights and recommendations.

```rust
pub fn get_market_insights(&self) -> Vec<String>
```

**Returns:**
- Vector of market insight strings

**Example:**
```rust
let insights = pigeon.get_market_insights();
for insight in insights {
    println!("📊 {}", insight);
}
```

#### `get_gas_prices`

Get current gas prices for all supported chains.

```rust
pub fn get_gas_prices(&self) -> Vec<GasPrice>
```

**Returns:**
- Vector of gas prices for each chain

**Example:**
```rust
let prices = pigeon.get_gas_prices();
for price in prices {
    println!("{}: ${:.2}", price.chain.name(), price.estimated_cost_usd);
}
```

### User Preferences

#### `update_preferences`

Update user preferences.

```rust
pub fn update_preferences(&mut self, preferences: UserPreferences)
```

**Parameters:**
- `preferences`: New user preferences

**Example:**
```rust
use pigeon_chain::types::{UserPreferences, Chain, AlertType};

let mut prefs = UserPreferences::default();
prefs.default_chain = Some(Chain::EthereumArbitrum);
prefs.high_value_threshold_usd = 5000.0;
prefs.auto_optimize_gas = true;

pigeon.update_preferences(prefs);
```

### Utility

#### `welcome_message`

Generate a personalized welcome message.

```rust
pub fn welcome_message(&self, user_name: &str) -> String
```

**Parameters:**
- `user_name`: User's name

**Returns:**
- Personalized welcome message

**Example:**
```rust
let message = pigeon.welcome_message("Alice");
println!("{}", message);
// Output: "Welcome back, Alice! 3 pending transactions need approval."
```

## Types

### `Chain`

Supported blockchain networks.

```rust
pub enum Chain {
    Ethereum,
    EthereumArbitrum,
    EthereumOptimism,
    BnbSmartChain,
}
```

**Methods:**
- `name(&self) -> &str`: Get chain name
- `chain_id(&self) -> u64`: Get chain ID

### `TokenType`

Supported token types.

```rust
pub enum TokenType {
    Native,
    Erc20 { contract_address: Address },
    Bep20 { contract_address: Address },
}
```

### `TransactionRequest`

Transaction request structure.

```rust
pub struct TransactionRequest {
    pub from: Address,
    pub to: Address,
    pub amount: String,
    pub token: TokenType,
    pub chain: Chain,
    pub gas_limit: Option<u64>,
    pub max_priority_fee: Option<u64>,
}
```

### `TransactionStatus`

Transaction status.

```rust
pub enum TransactionStatus {
    Pending,
    Confirmed { block_number: u64, confirmations: u32 },
    Failed { reason: String },
}
```

### `Transaction`

Complete transaction record.

```rust
pub struct Transaction {
    pub id: String,
    pub request: TransactionRequest,
    pub status: TransactionStatus,
    pub timestamp: DateTime<Utc>,
    pub gas_used: Option<u64>,
    pub gas_price: Option<u64>,
    pub transaction_hash: Option<String>,
}
```

### `PiaResponse`

Response from PIA.

```rust
pub struct PiaResponse {
    pub action: String,
    pub data: String,
    pub recommendation: Option<String>,
    pub confirmation_required: bool,
}
```

### `PortfolioStats`

Portfolio statistics.

```rust
pub struct PortfolioStats {
    pub total_transactions: u64,
    pub total_volume_usd: f64,
    pub most_used_chain: Chain,
    pub average_transaction_size_usd: f64,
    pub monthly_change_percent: f64,
}
```

### `BehavioralPattern`

Detected behavioral pattern.

```rust
pub struct BehavioralPattern {
    pub pattern_type: String,
    pub description: String,
    pub frequency: String,
    pub confidence: f64,
}
```

### `SecurityCheck`

Security check result.

```rust
pub struct SecurityCheck {
    pub address: Address,
    pub is_safe: bool,
    pub risk_score: u8,
    pub warnings: Vec<String>,
    pub scam_reports: u32,
}
```

### `GasPrice`

Gas price information.

```rust
pub struct GasPrice {
    pub chain: Chain,
    pub base_fee: u64,
    pub priority_fee: u64,
    pub estimated_cost_usd: f64,
    pub timestamp: DateTime<Utc>,
}
```

### `MarketAlert`

Market alert.

```rust
pub struct MarketAlert {
    pub alert_type: AlertType,
    pub message: String,
    pub severity: AlertSeverity,
    pub timestamp: DateTime<Utc>,
}
```

### `UserPreferences`

User preferences.

```rust
pub struct UserPreferences {
    pub default_chain: Option<Chain>,
    pub auto_optimize_gas: bool,
    pub high_value_threshold_usd: f64,
    pub alert_preferences: Vec<AlertType>,
    pub preferred_slippage_percent: f64,
}
```

**Default values:**
- `default_chain`: None
- `auto_optimize_gas`: true
- `high_value_threshold_usd`: 1000.0
- `alert_preferences`: [SecurityWarning, GasSpike, PortfolioThreshold]
- `preferred_slippage_percent`: 0.5

## Error Handling

### `TransactionError`

Transaction-related errors.

```rust
pub enum TransactionError {
    InvalidAddress(String),
    InsufficientBalance,
    GasEstimationFailed(String),
    TransactionFailed(String),
    UnsupportedChain(String),
    InvalidAmount(String),
}
```

**Example:**
```rust
match pigeon.executor.validate_request(&request) {
    Ok(_) => println!("Request is valid"),
    Err(TransactionError::InvalidAddress(addr)) => {
        println!("Invalid address: {}", addr);
    }
    Err(e) => println!("Error: {}", e),
}
```

## Usage Examples

### Complete Transaction Flow

```rust
use pigeon_chain::{PigeonChain, types::*};
use alloy_primitives::Address;

fn main() {
    let mut pigeon = PigeonChain::new();
    
    // Add wallet
    let wallet = Address::from([1u8; 20]);
    pigeon.add_wallet(wallet);
    
    // Check recipient security
    let recipient = Address::from([2u8; 20]);
    let security = pigeon.check_address_security(recipient);
    
    if !security.is_safe {
        println!("⚠️ Security warning: {:?}", security.warnings);
        return;
    }
    
    // Check gas prices
    let gas_prices = pigeon.get_gas_prices();
    let cheapest = gas_prices.iter()
        .min_by(|a, b| a.estimated_cost_usd
            .partial_cmp(&b.estimated_cost_usd)
            .unwrap())
        .unwrap();
    
    println!("Cheapest chain: {} (${:.2})", 
        cheapest.chain.name(), 
        cheapest.estimated_cost_usd);
    
    // Create and execute transaction
    let request = TransactionRequest {
        from: wallet,
        to: recipient,
        amount: "0.5".to_string(),
        token: TokenType::Native,
        chain: cheapest.chain,
        gas_limit: None,
        max_priority_fee: None,
    };
    
    let response = pigeon.execute_transaction(request);
    println!("{}", response.data);
    
    if let Some(rec) = response.recommendation {
        println!("💡 {}", rec);
    }
}
```

### Portfolio Analysis

```rust
use pigeon_chain::PigeonChain;

fn analyze_portfolio(pigeon: &mut PigeonChain) {
    // Get statistics
    let stats = pigeon.get_portfolio_stats();
    
    println!("Portfolio Summary:");
    println!("  Transactions: {}", stats.total_transactions);
    println!("  Volume: ${:.2}", stats.total_volume_usd);
    println!("  Avg Size: ${:.2}", stats.average_transaction_size_usd);
    println!("  Monthly Change: {:.1}%", stats.monthly_change_percent);
    
    // Get patterns
    let patterns = pigeon.get_behavioral_patterns();
    
    if !patterns.is_empty() {
        println!("\nBehavioral Patterns:");
        for pattern in patterns {
            println!("  • {} (confidence: {:.0}%)", 
                pattern.description, 
                pattern.confidence * 100.0);
        }
    }
}
```

### Market Monitoring

```rust
use pigeon_chain::PigeonChain;

fn monitor_market(pigeon: &PigeonChain) {
    // Get market insights
    let insights = pigeon.get_market_insights();
    
    println!("Market Intelligence:");
    for insight in insights {
        println!("  📊 {}", insight);
    }
    
    // Check gas prices
    let prices = pigeon.get_gas_prices();
    
    println!("\nGas Prices:");
    for price in prices {
        println!("  {} - ${:.2} ({})", 
            price.chain.name(),
            price.estimated_cost_usd,
            if price.base_fee > 50_000_000_000 { "🔴 HIGH" } 
            else { "🟢 NORMAL" }
        );
    }
}
```

## Best Practices

1. **Always validate addresses** before executing transactions
2. **Check gas prices** across chains to optimize costs
3. **Review security warnings** carefully
4. **Set appropriate preferences** for your use case
5. **Monitor portfolio statistics** regularly
6. **Use behavioral patterns** to optimize transaction timing
7. **Enable auto gas optimization** for cost savings
8. **Set high-value thresholds** appropriate for your risk tolerance

## Rate Limits and Constraints

- Security check cache: Unlimited entries
- Gas price history: Limited to 1000 entries
- Market alerts: Auto-cleanup after 24 hours
- Transaction history: Unlimited (consider periodic archival)

## Support

For issues, questions, or contributions, please refer to the main repository documentation.
