# Pigeon Chain AI Agent (PIA)

**PIA (Pigeon Intelligence Agent)** is the core AI of Pigeon Chain - a multi-chain Web3 transaction platform built on Linera Protocol.

## Features

### 1. Transaction Execution
- Execute multi-chain transactions (ETH/ERC-20, BNB/BEP-20)
- Address validation with checksum verification
- Transaction confirmation with gas fee estimation
- Support for ENS domain resolution

### 2. Multi-Chain Intelligence
- Auto-detect optimal chain for transactions
- Real-time gas price monitoring
- Cross-chain swap recommendations
- Network congestion analysis

### 3. Personalized Insights
- Transaction history analysis
- Portfolio allocation tracking
- Behavioral pattern recognition
- Custom alerts and notifications

### 4. Market Intelligence
- Real-time price alerts
- Market news synthesis
- Educational insights
- Historical pattern analysis

### 5. Security Protocols
- Address checksum validation
- Scam address detection
- High-value transaction confirmations
- Risk assessment and warnings

## Architecture

```
pigeon-chain/
├── src/
│   ├── lib.rs                    # Main application entry
│   ├── state.rs                  # Application state management
│   ├── types.rs                  # Core types and structures
│   ├── transaction_executor.rs   # Multi-chain transaction logic
│   ├── chain_intelligence.rs     # Gas optimization & routing
│   ├── portfolio_analyzer.rs     # User analytics
│   ├── market_intelligence.rs    # Market data & alerts
│   └── security.rs               # Security validation
```

## Usage

PIA operates through a conversational interface with the following capabilities:

### Transaction Commands
```
"Send 0.1 ETH to vitalik.eth on Ethereum"
"Transfer 50 BNB to 0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb on BSC"
```

### Intelligence Queries
```
"What's the optimal chain for this transaction?"
"Show my transaction history for this month"
"Alert me when ETH drops below $2000"
```

### Security Checks
```
"Is this address safe: 0x..."
"Verify transaction before sending"
```

## Safety Protocols

- ⚠️ **NEVER** requests private keys
- ✅ **ALWAYS** confirms transactions over $1000
- 🚨 **FLAGS** suspicious addresses and requests
- 📚 **EDUCATES** users on risks and best practices

## Supported Chains

- Ethereum (Mainnet, Arbitrum, Optimism)
- BNB Smart Chain

## Building

```bash
cargo build -p pigeon-chain
```

## Testing

```bash
cargo test -p pigeon-chain
```

## License

Apache-2.0
