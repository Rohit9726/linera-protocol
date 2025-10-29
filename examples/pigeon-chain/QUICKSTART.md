# Pigeon Chain Quick Start Guide

## 🚀 Get Started in 5 Minutes

### Prerequisites

- Rust 1.85.0 or later
- Cargo package manager

### Installation

1. **Clone the repository** (if not already done):
```bash
git clone https://github.com/linera-io/linera-protocol.git
cd linera-protocol
```

2. **Build Pigeon Chain**:
```bash
cargo build -p pigeon-chain
```

3. **Run tests**:
```bash
cargo test -p pigeon-chain
```

4. **Run the example**:
```bash
cargo run -p pigeon-chain --example basic_usage
```

## 📝 Your First Transaction

Create a new file `my_first_transaction.rs`:

```rust
use pigeon_chain::{PigeonChain, types::*};
use alloy_primitives::Address;

fn main() {
    // 1. Initialize PIA
    let mut pia = PigeonChain::new();
    println!("✅ PIA initialized!");
    
    // 2. Add your wallet
    let my_wallet = Address::from([1u8; 20]);
    pia.add_wallet(my_wallet);
    println!("✅ Wallet added: {:?}", my_wallet);
    
    // 3. Check recipient security
    let recipient = Address::from([2u8; 20]);
    let security = pia.check_address_security(recipient);
    
    if security.is_safe {
        println!("✅ Recipient is safe (risk score: {})", security.risk_score);
    } else {
        println!("⚠️ Warning: {}", security.warnings.join(", "));
        return;
    }
    
    // 4. Check gas prices
    let gas_prices = pia.get_gas_prices();
    println!("\n💰 Gas Prices:");
    for price in &gas_prices {
        println!("  {} - ${:.2}", price.chain.name(), price.estimated_cost_usd);
    }
    
    // 5. Create transaction
    let request = TransactionRequest {
        from: my_wallet,
        to: recipient,
        amount: "0.5".to_string(),
        token: TokenType::Native,
        chain: Chain::Ethereum,
        gas_limit: None,
        max_priority_fee: None,
    };
    
    // 6. Execute transaction
    let response = pia.execute_transaction(request);
    println!("\n📤 Transaction Response:");
    println!("  Action: {}", response.action);
    println!("  {}", response.data);
    
    if let Some(rec) = response.recommendation {
        println!("  💡 Recommendation: {}", rec);
    }
    
    println!("\n✅ Transaction complete!");
}
```

Run it:
```bash
cargo run --example my_first_transaction
```

## 🎯 Common Use Cases

### 1. Check Address Security

```rust
let address = Address::from([1u8; 20]);
let check = pia.check_address_security(address);

if !check.is_safe {
    println!("⚠️ Risk Score: {}/100", check.risk_score);
    for warning in check.warnings {
        println!("  - {}", warning);
    }
}
```

### 2. Find Cheapest Chain

```rust
let prices = pia.get_gas_prices();
let cheapest = prices.iter()
    .min_by(|a, b| a.estimated_cost_usd
        .partial_cmp(&b.estimated_cost_usd)
        .unwrap())
    .unwrap();

println!("Cheapest: {} at ${:.2}", 
    cheapest.chain.name(), 
    cheapest.estimated_cost_usd);
```

### 3. Analyze Your Portfolio

```rust
let stats = pia.get_portfolio_stats();

println!("📊 Portfolio Summary:");
println!("  Transactions: {}", stats.total_transactions);
println!("  Volume: ${:.2}", stats.total_volume_usd);
println!("  Favorite Chain: {}", stats.most_used_chain.name());
```

### 4. Get Market Insights

```rust
let insights = pia.get_market_insights();

println!("📈 Market Intelligence:");
for insight in insights {
    println!("  • {}", insight);
}
```

### 5. Detect Patterns

```rust
let patterns = pia.get_behavioral_patterns();

for pattern in patterns {
    println!("🔍 {}", pattern.description);
    println!("   Confidence: {:.0}%", pattern.confidence * 100.0);
}
```

## 🔧 Configuration

### Set User Preferences

```rust
use pigeon_chain::types::{UserPreferences, Chain, AlertType};

let mut prefs = UserPreferences::default();
prefs.default_chain = Some(Chain::EthereumArbitrum);
prefs.high_value_threshold_usd = 5000.0;
prefs.auto_optimize_gas = true;

pia.update_preferences(prefs);
```

### Customize Alert Preferences

```rust
let mut prefs = UserPreferences::default();
prefs.alert_preferences = vec![
    AlertType::SecurityWarning,
    AlertType::GasSpike,
    AlertType::PriceBreakout,
];

pia.update_preferences(prefs);
```

## 🛡️ Security Best Practices

1. **Always validate addresses**:
```rust
let check = pia.check_address_security(address);
if !check.is_safe {
    // Handle unsafe address
}
```

2. **Check gas prices before large transactions**:
```rust
let prices = pia.get_gas_prices();
// Compare and choose optimal chain
```

3. **Review security warnings**:
```rust
if response.confirmation_required {
    // Prompt user for confirmation
}
```

4. **Set appropriate thresholds**:
```rust
prefs.high_value_threshold_usd = 1000.0; // Adjust to your needs
```

## 📚 Learn More

- **API Documentation**: See [API.md](./API.md)
- **Architecture**: See [ARCHITECTURE.md](./ARCHITECTURE.md)
- **Testing**: See [TESTING.md](./TESTING.md)
- **Full Example**: See [examples/basic_usage.rs](./examples/basic_usage.rs)

## 🎨 Response Format

PIA responses follow this template:

```
[Action] + [Data] + [Recommendation] + [Confirmation]
```

Example:
```
⛽ Gas fee spike detected ($12 → $38)
📉 ETH price dipping 3%
✅ Recommend delay by 15 mins
❓ Postpone transaction? (Y/N)
```

## 🌐 Supported Chains

| Chain | Symbol | Chain ID |
|-------|--------|----------|
| Ethereum | ETH | 1 |
| Arbitrum | ETH | 42161 |
| Optimism | ETH | 10 |
| BNB Smart Chain | BNB | 56 |

## 💡 Tips & Tricks

### Tip 1: Batch Operations
```rust
// Add multiple wallets
for wallet in wallets {
    pia.add_wallet(wallet);
}
```

### Tip 2: Cache Security Checks
```rust
// First call checks and caches
let check1 = pia.check_address_security(address);

// Second call uses cache (faster)
let check2 = pia.check_address_security(address);
```

### Tip 3: Monitor Gas Trends
```rust
let prices = pia.get_gas_prices();
for price in prices {
    if price.base_fee > 50_000_000_000 {
        println!("⚠️ High gas on {}", price.chain.name());
    }
}
```

### Tip 4: Welcome Messages
```rust
let message = pia.welcome_message("Alice");
println!("{}", message);
// "Welcome back, Alice! 3 pending transactions need approval."
```

## 🐛 Troubleshooting

### Issue: Build fails
```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build -p pigeon-chain
```

### Issue: Tests fail
```bash
# Run with verbose output
cargo test -p pigeon-chain -- --nocapture

# Run specific test
cargo test -p pigeon-chain test_name -- --exact
```

### Issue: Import errors
```rust
// Make sure to import from the correct module
use pigeon_chain::{PigeonChain, types::*};
use alloy_primitives::Address;
```

## 🚦 Next Steps

1. ✅ Complete this quick start
2. 📖 Read the [API Documentation](./API.md)
3. 🏗️ Understand the [Architecture](./ARCHITECTURE.md)
4. 🧪 Explore [Testing Guide](./TESTING.md)
5. 💻 Build your own application!

## 📞 Support

- **Documentation**: Check the docs in this directory
- **Examples**: See `examples/` folder
- **Issues**: Report on GitHub
- **Community**: Join Linera Discord

## 🎉 You're Ready!

You now have everything you need to start building with Pigeon Chain AI Agent. Happy coding! 🚀

---

**Quick Reference Card**

```rust
// Initialize
let mut pia = PigeonChain::new();

// Add wallet
pia.add_wallet(address);

// Check security
let check = pia.check_address_security(address);

// Get gas prices
let prices = pia.get_gas_prices();

// Execute transaction
let response = pia.execute_transaction(request);

// Get portfolio stats
let stats = pia.get_portfolio_stats();

// Get market insights
let insights = pia.get_market_insights();

// Get patterns
let patterns = pia.get_behavioral_patterns();
```
