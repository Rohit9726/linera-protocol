# Pigeon Chain Architecture

## Overview

Pigeon Chain AI Agent (PIA) is a comprehensive multi-chain Web3 transaction platform built on the Linera Protocol. It provides intelligent transaction execution, gas optimization, portfolio analytics, and security features.

## System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     PigeonChain (Main)                      │
│  - Orchestrates all modules                                 │
│  - Manages application state                                │
│  - Provides unified API                                     │
└─────────────────────────────────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        │                     │                     │
        ▼                     ▼                     ▼
┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│ Transaction  │    │    Chain     │    │   Security   │
│  Executor    │    │ Intelligence │    │    Module    │
└──────────────┘    └──────────────┘    └──────────────┘
        │                     │                     │
        ▼                     ▼                     ▼
┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│  Portfolio   │    │   Market     │    │    State     │
│   Analyzer   │    │ Intelligence │    │  Management  │
└──────────────┘    └──────────────┘    └──────────────┘
```

## Core Modules

### 1. Transaction Executor (`transaction_executor.rs`)

**Responsibilities:**
- Validate transaction requests
- Estimate gas costs
- Prepare transactions for execution
- Execute transactions (simulated)
- Generate confirmation responses

**Key Features:**
- Multi-chain support (Ethereum, Arbitrum, Optimism, BNB Smart Chain)
- Address validation with checksum verification
- Gas estimation per chain
- USD cost calculation

**API:**
```rust
pub fn validate_request(&self, request: &TransactionRequest) -> Result<()>
pub fn estimate_gas(&self, request: &TransactionRequest) -> Result<u64>
pub fn prepare_transaction(&self, request: TransactionRequest) -> Result<Transaction>
pub fn execute_transaction(&self, transaction: Transaction) -> Result<Transaction>
```

### 2. Chain Intelligence (`chain_intelligence.rs`)

**Responsibilities:**
- Monitor gas prices across chains
- Recommend optimal chains for transactions
- Detect gas spikes and network congestion
- Analyze gas price trends
- Recommend execution timing

**Key Features:**
- Real-time gas price tracking
- Cross-chain comparison
- Congestion detection
- Trend analysis (increasing/decreasing/stable)
- Execution timing recommendations

**API:**
```rust
pub fn get_current_gas_prices(&self) -> Vec<GasPrice>
pub fn recommend_chain(&self, request: &TransactionRequest) -> ChainRecommendation
pub fn is_gas_spike(&self, chain: Chain) -> bool
pub fn detect_congestion(&self, chain: Chain) -> CongestionLevel
```

### 3. Security Module (`security.rs`)

**Responsibilities:**
- Validate addresses
- Detect scam addresses
- Assess transaction risk
- Generate security warnings
- Manage trusted/scam address lists

**Key Features:**
- Address checksum validation
- Scam detection database
- Risk scoring (0-100)
- Contract address detection
- High-value transaction confirmation

**API:**
```rust
pub fn validate_address(&self, address: &Address) -> SecurityCheck
pub fn validate_transaction(&self, request: &TransactionRequest) -> TransactionSecurityResult
pub fn report_scam(&mut self, address: Address)
pub fn requires_high_value_confirmation(&self, amount_usd: f64) -> bool
```

### 4. Portfolio Analyzer (`portfolio_analyzer.rs`)

**Responsibilities:**
- Analyze transaction history
- Calculate portfolio statistics
- Detect behavioral patterns
- Generate insights
- Track period summaries

**Key Features:**
- Transaction volume tracking
- Chain usage analysis
- Time-based pattern detection
- Recipient pattern detection
- Amount pattern detection

**API:**
```rust
pub fn analyze_portfolio(&self, transactions: &[Transaction]) -> PortfolioStats
pub fn detect_patterns(&self, transactions: &[Transaction]) -> Vec<BehavioralPattern>
pub fn get_period_summary(&self, transactions: &[Transaction], start: DateTime<Utc>, end: DateTime<Utc>) -> PeriodSummary
pub fn generate_insights(&self, stats: &PortfolioStats) -> Vec<String>
```

### 5. Market Intelligence (`market_intelligence.rs`)

**Responsibilities:**
- Track market prices
- Generate price alerts
- Analyze market trends
- Provide market sentiment
- Offer educational insights

**Key Features:**
- Real-time price tracking (ETH, BNB, BTC)
- Price breakout detection
- Trend analysis (upward/downward/sideways)
- Market sentiment (bullish/bearish/neutral)
- Educational content

**API:**
```rust
pub fn get_current_prices(&self) -> MarketPrices
pub fn check_price_breakout(&self, asset: &str, current_price: f64) -> Option<MarketAlert>
pub fn add_price_alert(&mut self, alert: PriceAlert)
pub fn analyze_trend(&self, asset: &str, historical_prices: &[f64]) -> TrendAnalysis
pub fn get_market_sentiment(&self) -> MarketSentiment
```

### 6. State Management (`state.rs`)

**Responsibilities:**
- Store application state
- Manage transaction history
- Cache security checks
- Track user preferences
- Store behavioral patterns

**Key Features:**
- Wallet tracking
- Transaction history
- Security check caching
- Alert management
- Pattern storage

**API:**
```rust
pub fn add_wallet(&mut self, address: Address)
pub fn add_transaction(&mut self, transaction: Transaction)
pub fn update_preferences(&mut self, preferences: UserPreferences)
pub fn cache_security_check(&mut self, address: Address, check: SecurityCheck)
pub fn add_behavioral_pattern(&mut self, pattern: BehavioralPattern)
```

## Data Flow

### Transaction Execution Flow

```
User Request
    │
    ▼
Security Validation ──► [FAIL] ──► Return Warning
    │
    │ [PASS]
    ▼
Chain Intelligence ──► Recommend Optimal Chain
    │
    ▼
Transaction Executor ──► Prepare Transaction
    │
    ▼
State Management ──► Store Transaction
    │
    ▼
Return Response to User
```

### Portfolio Analysis Flow

```
Transaction History
    │
    ▼
Portfolio Analyzer
    │
    ├──► Calculate Statistics
    │
    ├──► Detect Patterns
    │
    └──► Generate Insights
         │
         ▼
    Return to User
```

## Security Protocols

### Address Validation
1. Check for zero address
2. Verify checksum
3. Check against scam database
4. Detect contract addresses
5. Calculate risk score

### Transaction Validation
1. Validate sender address
2. Validate recipient address
3. Check for same address
4. Verify amount is positive
5. Check high-value threshold

### Risk Scoring
- **0-40**: Low risk (proceed)
- **41-70**: Medium risk (warn)
- **71-100**: High risk (block)

## Supported Chains

| Chain | Chain ID | Native Token | Gas Estimate |
|-------|----------|--------------|--------------|
| Ethereum | 1 | ETH | 21,000 |
| Arbitrum | 42161 | ETH | 15,000 |
| Optimism | 10 | ETH | 15,000 |
| BNB Smart Chain | 56 | BNB | 21,000 |

## Token Support

- **Native Tokens**: ETH, BNB
- **ERC-20**: Ethereum-based tokens
- **BEP-20**: BNB Chain-based tokens

## Future Enhancements

1. **Real Blockchain Integration**
   - Connect to actual RPC endpoints
   - Real transaction execution
   - Block confirmation tracking

2. **Advanced Analytics**
   - Machine learning for pattern detection
   - Predictive gas price modeling
   - Portfolio optimization suggestions

3. **Enhanced Security**
   - Integration with external scam databases
   - Multi-signature support
   - Hardware wallet integration

4. **Cross-Chain Features**
   - Bridge integration
   - Cross-chain swaps
   - Liquidity aggregation

5. **User Interface**
   - Web dashboard
   - Mobile app
   - Browser extension

## Testing Strategy

### Unit Tests
- Each module has comprehensive unit tests
- Test coverage for all public APIs
- Edge case handling

### Integration Tests
- End-to-end transaction flows
- Multi-module interactions
- State persistence

### Security Tests
- Address validation edge cases
- Scam detection accuracy
- Risk scoring validation

## Performance Considerations

- **Caching**: Security checks are cached to reduce redundant validations
- **State Management**: Efficient data structures for fast lookups
- **Gas History**: Limited to 1000 entries to prevent memory bloat
- **Alert Management**: Automatic cleanup of old alerts (>24 hours)

## Error Handling

All modules use `Result<T, E>` for error handling:
- `TransactionError`: Transaction-related errors
- Clear error messages for user feedback
- Graceful degradation when services unavailable
