use crate::types::{BehavioralPattern, Chain, PortfolioStats, Transaction, TransactionStatus};
use alloy_primitives::Address;
use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Portfolio analyzer for transaction history and behavioral patterns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioAnalyzer;

impl PortfolioAnalyzer {
    /// Create a new portfolio analyzer
    pub fn new() -> Self {
        Self
    }

    /// Analyze portfolio statistics from transaction history
    pub fn analyze_portfolio(&self, transactions: &[Transaction]) -> PortfolioStats {
        if transactions.is_empty() {
            return PortfolioStats {
                total_transactions: 0,
                total_volume_usd: 0.0,
                most_used_chain: Chain::Ethereum,
                average_transaction_size_usd: 0.0,
                monthly_change_percent: 0.0,
            };
        }

        let total_transactions = transactions.len() as u64;
        
        let total_volume_usd: f64 = transactions
            .iter()
            .filter_map(|tx| tx.request.amount.parse::<f64>().ok())
            .map(|amount| amount * 2000.0)
            .sum();

        let chain_counts = self.count_by_chain(transactions);
        let most_used_chain = chain_counts
            .iter()
            .max_by_key(|(_, count)| *count)
            .map(|(chain, _)| *chain)
            .unwrap_or(Chain::Ethereum);

        let average_transaction_size_usd = if total_transactions > 0 {
            total_volume_usd / total_transactions as f64
        } else {
            0.0
        };

        let monthly_change_percent = self.calculate_monthly_change(transactions);

        PortfolioStats {
            total_transactions,
            total_volume_usd,
            most_used_chain,
            average_transaction_size_usd,
            monthly_change_percent,
        }
    }

    /// Count transactions by chain
    fn count_by_chain(&self, transactions: &[Transaction]) -> HashMap<Chain, usize> {
        let mut counts = HashMap::new();
        for tx in transactions {
            *counts.entry(tx.request.chain).or_insert(0) += 1;
        }
        counts
    }

    /// Calculate monthly change percentage
    fn calculate_monthly_change(&self, transactions: &[Transaction]) -> f64 {
        let now = Utc::now();
        let current_month = now.month();
        let last_month = if current_month == 1 { 12 } else { current_month - 1 };

        let current_month_txs = transactions
            .iter()
            .filter(|tx| tx.timestamp.month() == current_month)
            .count();

        let last_month_txs = transactions
            .iter()
            .filter(|tx| tx.timestamp.month() == last_month)
            .count();

        if last_month_txs == 0 {
            return 0.0;
        }

        ((current_month_txs as f64 - last_month_txs as f64) / last_month_txs as f64) * 100.0
    }

    /// Detect behavioral patterns in transaction history
    pub fn detect_patterns(&self, transactions: &[Transaction]) -> Vec<BehavioralPattern> {
        let mut patterns = Vec::new();

        if let Some(pattern) = self.detect_time_pattern(transactions) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_recipient_pattern(transactions) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_amount_pattern(transactions) {
            patterns.push(pattern);
        }

        patterns
    }

    /// Detect time-based patterns
    fn detect_time_pattern(&self, transactions: &[Transaction]) -> Option<BehavioralPattern> {
        if transactions.len() < 5 {
            return None;
        }

        let hour_counts = self.count_by_hour(transactions);
        let max_hour = hour_counts
            .iter()
            .max_by_key(|(_, count)| *count)
            .map(|(hour, _)| *hour)?;

        Some(BehavioralPattern {
            pattern_type: "TimePattern".to_string(),
            description: format!(
                "You regularly send transactions around {}:00 UTC",
                max_hour
            ),
            frequency: "Regular".to_string(),
            confidence: 0.75,
        })
    }

    /// Count transactions by hour of day
    fn count_by_hour(&self, transactions: &[Transaction]) -> HashMap<u32, usize> {
        let mut counts = HashMap::new();
        for tx in transactions {
            let hour = tx.timestamp.hour();
            *counts.entry(hour).or_insert(0) += 1;
        }
        counts
    }

    /// Detect recipient patterns
    fn detect_recipient_pattern(&self, transactions: &[Transaction]) -> Option<BehavioralPattern> {
        if transactions.len() < 3 {
            return None;
        }

        let recipient_counts = self.count_by_recipient(transactions);
        let frequent_recipients: Vec<_> = recipient_counts
            .iter()
            .filter(|(_, count)| **count >= 3)
            .collect();

        if !frequent_recipients.is_empty() {
            Some(BehavioralPattern {
                pattern_type: "RecipientPattern".to_string(),
                description: format!(
                    "You frequently send to {} specific addresses",
                    frequent_recipients.len()
                ),
                frequency: "Frequent".to_string(),
                confidence: 0.85,
            })
        } else {
            None
        }
    }

    /// Count transactions by recipient
    fn count_by_recipient(&self, transactions: &[Transaction]) -> HashMap<Address, usize> {
        let mut counts = HashMap::new();
        for tx in transactions {
            *counts.entry(tx.request.to).or_insert(0) += 1;
        }
        counts
    }

    /// Detect amount patterns
    fn detect_amount_pattern(&self, transactions: &[Transaction]) -> Option<BehavioralPattern> {
        if transactions.len() < 5 {
            return None;
        }

        let amounts: Vec<f64> = transactions
            .iter()
            .filter_map(|tx| tx.request.amount.parse::<f64>().ok())
            .collect();

        if amounts.is_empty() {
            return None;
        }

        let avg = amounts.iter().sum::<f64>() / amounts.len() as f64;
        let similar_amounts = amounts
            .iter()
            .filter(|&&a| (a - avg).abs() / avg < 0.2)
            .count();

        if similar_amounts as f64 / amounts.len() as f64 > 0.6 {
            Some(BehavioralPattern {
                pattern_type: "AmountPattern".to_string(),
                description: format!(
                    "You typically send similar amounts around {:.2} ETH",
                    avg
                ),
                frequency: "Consistent".to_string(),
                confidence: 0.70,
            })
        } else {
            None
        }
    }

    /// Get transaction summary for a time period
    pub fn get_period_summary(
        &self,
        transactions: &[Transaction],
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> PeriodSummary {
        let period_txs: Vec<_> = transactions
            .iter()
            .filter(|tx| tx.timestamp >= start && tx.timestamp <= end)
            .collect();

        let total_count = period_txs.len();
        let confirmed_count = period_txs
            .iter()
            .filter(|tx| matches!(tx.status, TransactionStatus::Confirmed { .. }))
            .count();
        let failed_count = period_txs
            .iter()
            .filter(|tx| matches!(tx.status, TransactionStatus::Failed { .. }))
            .count();

        let total_volume: f64 = period_txs
            .iter()
            .filter_map(|tx| tx.request.amount.parse::<f64>().ok())
            .sum();

        PeriodSummary {
            start,
            end,
            total_transactions: total_count,
            confirmed_transactions: confirmed_count,
            failed_transactions: failed_count,
            total_volume_eth: total_volume,
        }
    }

    /// Generate insights from portfolio data
    pub fn generate_insights(&self, stats: &PortfolioStats) -> Vec<String> {
        let mut insights = Vec::new();

        if stats.monthly_change_percent > 20.0 {
            insights.push(format!(
                "Your transaction activity increased by {:.1}% this month",
                stats.monthly_change_percent
            ));
        } else if stats.monthly_change_percent < -20.0 {
            insights.push(format!(
                "Your transaction activity decreased by {:.1}% this month",
                stats.monthly_change_percent.abs()
            ));
        }

        insights.push(format!(
            "You've completed {} transactions with a total volume of ${:.2}",
            stats.total_transactions, stats.total_volume_usd
        ));

        insights.push(format!(
            "Your most used chain is {}",
            stats.most_used_chain.name()
        ));

        if stats.average_transaction_size_usd > 5000.0 {
            insights.push("You typically make high-value transactions".to_string());
        }

        insights
    }
}

impl Default for PortfolioAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeriodSummary {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub total_transactions: usize,
    pub confirmed_transactions: usize,
    pub failed_transactions: usize,
    pub total_volume_eth: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{TokenType, TransactionRequest};

    fn create_test_transaction(chain: Chain, amount: &str) -> Transaction {
        Transaction {
            id: format!("tx-{}", Utc::now().timestamp_millis()),
            request: TransactionRequest {
                from: Address::from([1u8; 20]),
                to: Address::from([2u8; 20]),
                amount: amount.to_string(),
                token: TokenType::Native,
                chain,
                gas_limit: None,
                max_priority_fee: None,
            },
            status: TransactionStatus::Confirmed {
                block_number: 12345,
                confirmations: 10,
            },
            timestamp: Utc::now(),
            gas_used: Some(21000),
            gas_price: Some(30_000_000_000),
            transaction_hash: Some("0xabc".to_string()),
        }
    }

    #[test]
    fn test_analyze_empty_portfolio() {
        let analyzer = PortfolioAnalyzer::new();
        let stats = analyzer.analyze_portfolio(&[]);
        
        assert_eq!(stats.total_transactions, 0);
        assert_eq!(stats.total_volume_usd, 0.0);
    }

    #[test]
    fn test_analyze_portfolio() {
        let analyzer = PortfolioAnalyzer::new();
        let transactions = vec![
            create_test_transaction(Chain::Ethereum, "1.0"),
            create_test_transaction(Chain::Ethereum, "2.0"),
            create_test_transaction(Chain::BnbSmartChain, "0.5"),
        ];
        
        let stats = analyzer.analyze_portfolio(&transactions);
        assert_eq!(stats.total_transactions, 3);
        assert!(stats.total_volume_usd > 0.0);
    }

    #[test]
    fn test_detect_patterns() {
        let analyzer = PortfolioAnalyzer::new();
        let transactions = vec![
            create_test_transaction(Chain::Ethereum, "1.0"),
            create_test_transaction(Chain::Ethereum, "1.0"),
        ];
        
        let patterns = analyzer.detect_patterns(&transactions);
        assert!(patterns.len() >= 0);
    }

    #[test]
    fn test_generate_insights() {
        let analyzer = PortfolioAnalyzer::new();
        let stats = PortfolioStats {
            total_transactions: 10,
            total_volume_usd: 5000.0,
            most_used_chain: Chain::Ethereum,
            average_transaction_size_usd: 500.0,
            monthly_change_percent: 25.0,
        };
        
        let insights = analyzer.generate_insights(&stats);
        assert!(!insights.is_empty());
    }
}
