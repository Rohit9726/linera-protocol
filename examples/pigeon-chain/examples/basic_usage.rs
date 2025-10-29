/*!
# Basic Usage Example for Pigeon Chain AI Agent

This example demonstrates the core functionality of PIA (Pigeon Intelligence Agent).
*/

use alloy_primitives::Address;
use pigeon_chain::{
    types::{Chain, TokenType, TransactionRequest, UserPreferences},
    PigeonChain,
};

fn main() {
    println!("=== Pigeon Chain AI Agent (PIA) Demo ===\n");

    let mut pigeon = PigeonChain::new();

    println!("1. Welcome Message");
    let welcome = pigeon.welcome_message("Alex");
    println!("   {}\n", welcome);

    println!("2. Adding Wallet");
    let wallet_address = Address::from([1u8; 20]);
    pigeon.add_wallet(wallet_address);
    println!("   Wallet added: {:?}\n", wallet_address);

    println!("3. Checking Address Security");
    let recipient = Address::from([2u8; 20]);
    let security_check = pigeon.check_address_security(recipient);
    println!("   Address: {:?}", recipient);
    println!("   Safe: {}", security_check.is_safe);
    println!("   Risk Score: {}", security_check.risk_score);
    println!("   Warnings: {:?}\n", security_check.warnings);

    println!("4. Getting Current Gas Prices");
    let gas_prices = pigeon.get_gas_prices();
    for price in &gas_prices {
        println!(
            "   {}: ${:.2} (Base: {} wei)",
            price.chain.name(),
            price.estimated_cost_usd,
            price.base_fee
        );
    }
    println!();

    println!("5. Creating Transaction Request");
    let request = TransactionRequest {
        from: wallet_address,
        to: recipient,
        amount: "0.5".to_string(),
        token: TokenType::Native,
        chain: Chain::Ethereum,
        gas_limit: None,
        max_priority_fee: None,
    };
    println!("   From: {:?}", request.from);
    println!("   To: {:?}", request.to);
    println!("   Amount: {} ETH", request.amount);
    println!("   Chain: {}\n", request.chain.name());

    println!("6. Executing Transaction");
    let response = pigeon.execute_transaction(request);
    println!("   Action: {}", response.action);
    println!("   Data: {}", response.data);
    if let Some(rec) = response.recommendation {
        println!("   Recommendation: {}", rec);
    }
    println!("   Confirmation Required: {}\n", response.confirmation_required);

    println!("7. Portfolio Statistics");
    let stats = pigeon.get_portfolio_stats();
    println!("   Total Transactions: {}", stats.total_transactions);
    println!("   Total Volume: ${:.2}", stats.total_volume_usd);
    println!("   Most Used Chain: {}", stats.most_used_chain.name());
    println!(
        "   Average Transaction: ${:.2}",
        stats.average_transaction_size_usd
    );
    println!(
        "   Monthly Change: {:.1}%\n",
        stats.monthly_change_percent
    );

    println!("8. Market Insights");
    let insights = pigeon.get_market_insights();
    for (i, insight) in insights.iter().enumerate() {
        println!("   {}. {}", i + 1, insight);
    }
    println!();

    println!("9. Behavioral Patterns");
    let patterns = pigeon.get_behavioral_patterns();
    if patterns.is_empty() {
        println!("   No patterns detected yet (need more transaction history)");
    } else {
        for pattern in patterns {
            println!("   Type: {}", pattern.pattern_type);
            println!("   Description: {}", pattern.description);
            println!("   Confidence: {:.0}%", pattern.confidence * 100.0);
        }
    }
    println!();

    println!("10. Updating User Preferences");
    let mut prefs = UserPreferences::default();
    prefs.default_chain = Some(Chain::EthereumArbitrum);
    prefs.high_value_threshold_usd = 5000.0;
    pigeon.update_preferences(prefs);
    println!("   Preferences updated successfully\n");

    println!("=== Demo Complete ===");
}
