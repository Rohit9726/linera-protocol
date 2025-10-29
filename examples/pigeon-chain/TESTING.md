# Testing Guide for Pigeon Chain

## Overview

This document describes the testing strategy and test coverage for the Pigeon Chain AI Agent.

## Test Structure

Each module includes comprehensive unit tests covering:
- Core functionality
- Edge cases
- Error handling
- Integration points

## Running Tests

### All Tests
```bash
cargo test -p pigeon-chain
```

### Specific Module Tests
```bash
cargo test -p pigeon-chain --lib types
cargo test -p pigeon-chain --lib state
cargo test -p pigeon-chain --lib transaction_executor
cargo test -p pigeon-chain --lib chain_intelligence
cargo test -p pigeon-chain --lib security
cargo test -p pigeon-chain --lib portfolio_analyzer
cargo test -p pigeon-chain --lib market_intelligence
```

### With Output
```bash
cargo test -p pigeon-chain -- --nocapture
```

### Verbose Mode
```bash
cargo test -p pigeon-chain -- --test-threads=1 --nocapture
```

## Test Coverage by Module

### 1. Types Module (`types.rs`)

**Tests:**
- `test_chain_properties`: Validates chain names and IDs
- `test_default_preferences`: Verifies default user preferences

**Coverage:**
- Chain enum methods
- Default implementations
- Serialization/deserialization

### 2. State Module (`state.rs`)

**Tests:**
- `test_add_wallet`: Wallet addition and deduplication
- `test_add_transaction`: Transaction storage
- `test_pending_transactions`: Pending transaction filtering

**Coverage:**
- Wallet management
- Transaction history
- State queries
- Cache operations

### 3. Transaction Executor (`transaction_executor.rs`)

**Tests:**
- `test_validate_request`: Request validation
- `test_invalid_address`: Zero address rejection
- `test_estimate_gas`: Gas estimation per chain
- `test_prepare_transaction`: Transaction preparation
- `test_calculate_cost_usd`: USD cost calculation

**Coverage:**
- Address validation
- Gas estimation
- Transaction preparation
- Cost calculation
- Error handling

### 4. Chain Intelligence (`chain_intelligence.rs`)

**Tests:**
- `test_get_current_gas_prices`: Gas price retrieval
- `test_recommend_chain`: Chain recommendation logic
- `test_detect_congestion`: Congestion detection
- `test_gas_trend_stable`: Trend analysis

**Coverage:**
- Gas price tracking
- Chain recommendations
- Congestion detection
- Trend analysis

### 5. Security Module (`security.rs`)

**Tests:**
- `test_validate_zero_address`: Zero address detection
- `test_validate_normal_address`: Normal address validation
- `test_validate_transaction`: Transaction security checks
- `test_same_address_transaction`: Same address detection
- `test_high_value_confirmation`: High-value threshold
- `test_report_scam`: Scam reporting

**Coverage:**
- Address validation
- Risk scoring
- Scam detection
- Transaction validation
- Warning generation

### 6. Portfolio Analyzer (`portfolio_analyzer.rs`)

**Tests:**
- `test_analyze_empty_portfolio`: Empty portfolio handling
- `test_analyze_portfolio`: Portfolio statistics
- `test_detect_patterns`: Pattern detection
- `test_generate_insights`: Insight generation

**Coverage:**
- Portfolio statistics
- Pattern detection
- Insight generation
- Period summaries

### 7. Market Intelligence (`market_intelligence.rs`)

**Tests:**
- `test_get_current_prices`: Price retrieval
- `test_check_price_breakout`: Breakout detection
- `test_add_price_alert`: Alert management
- `test_get_market_sentiment`: Sentiment analysis
- `test_analyze_trend`: Trend analysis
- `test_generate_market_insights`: Insight generation
- `test_educational_insight`: Educational content

**Coverage:**
- Price tracking
- Alert management
- Sentiment analysis
- Trend analysis
- Educational insights

### 8. Main Library (`lib.rs`)

**Tests:**
- `test_new_pigeon_chain`: Initialization
- `test_add_wallet`: Wallet management
- `test_execute_transaction`: Transaction execution
- `test_check_address_security`: Security checks
- `test_get_gas_prices`: Gas price retrieval
- `test_welcome_message`: Message generation
- `test_get_portfolio_stats`: Portfolio statistics
- `test_get_market_insights`: Market insights

**Coverage:**
- Full integration
- API surface
- State management
- Module coordination

## Test Scenarios

### Scenario 1: Basic Transaction Flow

```rust
#[test]
fn test_basic_transaction_flow() {
    let mut pigeon = PigeonChain::new();
    
    // Add wallet
    let wallet = Address::from([1u8; 20]);
    pigeon.add_wallet(wallet);
    assert_eq!(pigeon.state().tracked_wallets.len(), 1);
    
    // Create request
    let request = TransactionRequest {
        from: wallet,
        to: Address::from([2u8; 20]),
        amount: "1.0".to_string(),
        token: TokenType::Native,
        chain: Chain::Ethereum,
        gas_limit: None,
        max_priority_fee: None,
    };
    
    // Execute
    let response = pigeon.execute_transaction(request);
    assert!(!response.action.is_empty());
}
```

### Scenario 2: Security Validation

```rust
#[test]
fn test_security_validation() {
    let mut pigeon = PigeonChain::new();
    
    // Check zero address
    let check = pigeon.check_address_security(Address::ZERO);
    assert!(!check.is_safe);
    assert_eq!(check.risk_score, 100);
    
    // Check normal address
    let normal = Address::from([1u8; 20]);
    let check = pigeon.check_address_security(normal);
    assert!(check.risk_score < 100);
}
```

### Scenario 3: Gas Optimization

```rust
#[test]
fn test_gas_optimization() {
    let pigeon = PigeonChain::new();
    
    // Get gas prices
    let prices = pigeon.get_gas_prices();
    assert_eq!(prices.len(), 4);
    
    // Find cheapest
    let cheapest = prices.iter()
        .min_by(|a, b| a.estimated_cost_usd
            .partial_cmp(&b.estimated_cost_usd)
            .unwrap())
        .unwrap();
    
    assert!(cheapest.estimated_cost_usd > 0.0);
}
```

### Scenario 4: Portfolio Analysis

```rust
#[test]
fn test_portfolio_analysis() {
    let mut pigeon = PigeonChain::new();
    
    // Add transactions
    for i in 0..5 {
        let request = TransactionRequest {
            from: Address::from([1u8; 20]),
            to: Address::from([2u8; 20]),
            amount: format!("{}.0", i + 1),
            token: TokenType::Native,
            chain: Chain::Ethereum,
            gas_limit: None,
            max_priority_fee: None,
        };
        pigeon.execute_transaction(request);
    }
    
    // Analyze
    let stats = pigeon.get_portfolio_stats();
    assert!(stats.total_transactions > 0);
}
```

## Edge Cases Tested

### Address Validation
- ✅ Zero address
- ✅ Valid addresses
- ✅ Contract addresses
- ✅ New addresses
- ✅ Scam addresses

### Transaction Validation
- ✅ Invalid amounts
- ✅ Same sender/recipient
- ✅ Unsupported chains
- ✅ Missing fields
- ✅ High-value transactions

### Gas Estimation
- ✅ Different chains
- ✅ Different token types
- ✅ Gas spikes
- ✅ Network congestion

### Portfolio Analysis
- ✅ Empty portfolio
- ✅ Single transaction
- ✅ Multiple transactions
- ✅ Different chains
- ✅ Pattern detection

### Market Intelligence
- ✅ Price breakouts
- ✅ Trend analysis
- ✅ Sentiment analysis
- ✅ Alert management

## Performance Tests

### Memory Usage
```rust
#[test]
fn test_memory_efficiency() {
    let mut pigeon = PigeonChain::new();
    
    // Add 1000 transactions
    for i in 0..1000 {
        let tx = create_test_transaction();
        pigeon.state_mut().add_transaction(tx);
    }
    
    // Verify state is manageable
    assert_eq!(pigeon.state().transactions.len(), 1000);
}
```

### Cache Performance
```rust
#[test]
fn test_cache_performance() {
    let mut pigeon = PigeonChain::new();
    let address = Address::from([1u8; 20]);
    
    // First check (uncached)
    let check1 = pigeon.check_address_security(address);
    
    // Second check (cached)
    let check2 = pigeon.check_address_security(address);
    
    assert_eq!(check1.risk_score, check2.risk_score);
}
```

## Integration Tests

### End-to-End Transaction
```rust
#[test]
fn test_e2e_transaction() {
    let mut pigeon = PigeonChain::new();
    
    // Setup
    let wallet = Address::from([1u8; 20]);
    pigeon.add_wallet(wallet);
    
    // Security check
    let recipient = Address::from([2u8; 20]);
    let security = pigeon.check_address_security(recipient);
    assert!(security.risk_score < 100);
    
    // Gas check
    let prices = pigeon.get_gas_prices();
    assert!(!prices.is_empty());
    
    // Execute
    let request = TransactionRequest {
        from: wallet,
        to: recipient,
        amount: "1.0".to_string(),
        token: TokenType::Native,
        chain: Chain::Ethereum,
        gas_limit: None,
        max_priority_fee: None,
    };
    
    let response = pigeon.execute_transaction(request);
    assert!(response.confirmation_required);
    
    // Verify state
    assert!(pigeon.state().total_transactions() > 0);
}
```

## Continuous Integration

### Pre-commit Checks
```bash
# Format check
cargo fmt --check -p pigeon-chain

# Linting
cargo clippy -p pigeon-chain -- -D warnings

# Tests
cargo test -p pigeon-chain

# Documentation
cargo doc -p pigeon-chain --no-deps
```

### CI Pipeline
```yaml
test:
  - cargo fmt --check
  - cargo clippy -- -D warnings
  - cargo test --all-features
  - cargo test --no-default-features
  - cargo doc --no-deps
```

## Test Coverage Goals

- **Unit Tests**: 90%+ coverage
- **Integration Tests**: All major flows
- **Edge Cases**: All identified scenarios
- **Error Paths**: All error types

## Known Limitations

1. **Simulated Execution**: Transactions are not executed on real chains
2. **Mock Data**: Gas prices and market data are simulated
3. **No Network Calls**: All operations are local
4. **Limited History**: Gas history capped at 1000 entries

## Future Test Enhancements

1. **Property-based Testing**: Use proptest for fuzzing
2. **Benchmark Tests**: Performance benchmarks with criterion
3. **Integration Tests**: Real blockchain integration tests
4. **Load Tests**: High-volume transaction testing
5. **Security Audits**: Third-party security testing

## Running Example

```bash
# Run the basic usage example
cargo run -p pigeon-chain --example basic_usage
```

## Debugging Tests

### Enable Logging
```bash
RUST_LOG=debug cargo test -p pigeon-chain -- --nocapture
```

### Run Single Test
```bash
cargo test -p pigeon-chain test_execute_transaction -- --exact --nocapture
```

### Show Test Output
```bash
cargo test -p pigeon-chain -- --show-output
```

## Test Maintenance

- Update tests when adding new features
- Ensure backward compatibility
- Document test assumptions
- Keep test data realistic
- Review test coverage regularly

## Contributing Tests

When contributing:
1. Add tests for new features
2. Update existing tests if behavior changes
3. Ensure all tests pass
4. Add integration tests for complex features
5. Document test scenarios
