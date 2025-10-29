use crate::types::{AlertSeverity, AlertType, MarketAlert};
use chrono::Utc;
use serde::{Deserialize, Serialize};

/// Market intelligence for price tracking and alerts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketIntelligence {
    /// Price thresholds for alerts
    price_alerts: Vec<PriceAlert>,
}

impl MarketIntelligence {
    /// Create a new market intelligence module
    pub fn new() -> Self {
        Self {
            price_alerts: Vec::new(),
        }
    }

    /// Get current market prices (simulated)
    pub fn get_current_prices(&self) -> MarketPrices {
        MarketPrices {
            eth_usd: 2000.0,
            bnb_usd: 300.0,
            btc_usd: 45000.0,
            timestamp: Utc::now(),
        }
    }

    /// Check for price breakouts
    pub fn check_price_breakout(&self, asset: &str, current_price: f64) -> Option<MarketAlert> {
        let threshold = match asset {
            "ETH" => 2500.0,
            "BNB" => 400.0,
            "BTC" => 50000.0,
            _ => return None,
        };

        if current_price >= threshold {
            Some(MarketAlert {
                alert_type: AlertType::PriceBreakout,
                message: format!(
                    "{} just broke ${:.0} - currently at ${:.2}",
                    asset, threshold, current_price
                ),
                severity: AlertSeverity::Info,
                timestamp: Utc::now(),
            })
        } else {
            None
        }
    }

    /// Add a price alert
    pub fn add_price_alert(&mut self, alert: PriceAlert) {
        self.price_alerts.push(alert);
    }

    /// Check all price alerts
    pub fn check_alerts(&self, prices: &MarketPrices) -> Vec<MarketAlert> {
        let mut alerts = Vec::new();

        for alert in &self.price_alerts {
            if let Some(market_alert) = self.evaluate_alert(alert, prices) {
                alerts.push(market_alert);
            }
        }

        alerts
    }

    /// Evaluate a single price alert
    fn evaluate_alert(&self, alert: &PriceAlert, prices: &MarketPrices) -> Option<MarketAlert> {
        let current_price = match alert.asset.as_str() {
            "ETH" => prices.eth_usd,
            "BNB" => prices.bnb_usd,
            "BTC" => prices.btc_usd,
            _ => return None,
        };

        let triggered = match alert.condition {
            AlertCondition::Above => current_price > alert.threshold,
            AlertCondition::Below => current_price < alert.threshold,
        };

        if triggered {
            Some(MarketAlert {
                alert_type: AlertType::PriceBreakout,
                message: format!(
                    "{} is now ${:.2} (alert threshold: ${:.2})",
                    alert.asset, current_price, alert.threshold
                ),
                severity: AlertSeverity::Info,
                timestamp: Utc::now(),
            })
        } else {
            None
        }
    }

    /// Get market sentiment (simplified)
    pub fn get_market_sentiment(&self) -> MarketSentiment {
        let prices = self.get_current_prices();
        
        if prices.eth_usd > 2500.0 && prices.btc_usd > 50000.0 {
            MarketSentiment::Bullish
        } else if prices.eth_usd < 1800.0 && prices.btc_usd < 40000.0 {
            MarketSentiment::Bearish
        } else {
            MarketSentiment::Neutral
        }
    }

    /// Generate market insights
    pub fn generate_market_insights(&self) -> Vec<String> {
        let mut insights = Vec::new();
        let prices = self.get_current_prices();
        let sentiment = self.get_market_sentiment();

        insights.push(format!(
            "Current prices: ETH ${:.2}, BNB ${:.2}, BTC ${:.2}",
            prices.eth_usd, prices.bnb_usd, prices.btc_usd
        ));

        insights.push(format!("Market sentiment: {:?}", sentiment));

        match sentiment {
            MarketSentiment::Bullish => {
                insights.push("Markets are showing strength. Consider DCA strategies.".to_string());
            }
            MarketSentiment::Bearish => {
                insights.push("Markets are weak. Exercise caution with large transactions.".to_string());
            }
            MarketSentiment::Neutral => {
                insights.push("Markets are stable. Good time for planned transactions.".to_string());
            }
        }

        insights
    }

    /// Analyze price trend
    pub fn analyze_trend(&self, asset: &str, historical_prices: &[f64]) -> TrendAnalysis {
        if historical_prices.len() < 2 {
            return TrendAnalysis {
                trend: Trend::Unknown,
                strength: 0.0,
                description: "Insufficient data for trend analysis".to_string(),
            };
        }

        let recent = &historical_prices[historical_prices.len().saturating_sub(5)..];
        let older = &historical_prices[..historical_prices.len().saturating_sub(5)];

        if recent.is_empty() || older.is_empty() {
            return TrendAnalysis {
                trend: Trend::Unknown,
                strength: 0.0,
                description: "Insufficient data for trend analysis".to_string(),
            };
        }

        let recent_avg = recent.iter().sum::<f64>() / recent.len() as f64;
        let older_avg = older.iter().sum::<f64>() / older.len() as f64;

        let change_percent = ((recent_avg - older_avg) / older_avg) * 100.0;

        let (trend, description) = if change_percent > 5.0 {
            (
                Trend::Upward,
                format!("{} is trending up (+{:.1}%)", asset, change_percent),
            )
        } else if change_percent < -5.0 {
            (
                Trend::Downward,
                format!("{} is trending down ({:.1}%)", asset, change_percent),
            )
        } else {
            (
                Trend::Sideways,
                format!("{} is moving sideways", asset),
            )
        };

        TrendAnalysis {
            trend,
            strength: change_percent.abs(),
            description,
        }
    }

    /// Get educational insight about market conditions
    pub fn get_educational_insight(&self, condition: &str) -> String {
        match condition {
            "dip" => {
                "This dip resembles historical accumulation patterns. \
                 Consider dollar-cost averaging if you believe in long-term value."
                    .to_string()
            }
            "spike" => {
                "Price spikes often lead to corrections. \
                 Consider taking partial profits or waiting for consolidation."
                    .to_string()
            }
            "consolidation" => {
                "Consolidation periods often precede significant moves. \
                 Monitor volume and support/resistance levels."
                    .to_string()
            }
            _ => "Market conditions are dynamic. Always do your own research.".to_string(),
        }
    }
}

impl Default for MarketIntelligence {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketPrices {
    pub eth_usd: f64,
    pub bnb_usd: f64,
    pub btc_usd: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceAlert {
    pub asset: String,
    pub threshold: f64,
    pub condition: AlertCondition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertCondition {
    Above,
    Below,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketSentiment {
    Bullish,
    Bearish,
    Neutral,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendAnalysis {
    pub trend: Trend,
    pub strength: f64,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trend {
    Upward,
    Downward,
    Sideways,
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_current_prices() {
        let market = MarketIntelligence::new();
        let prices = market.get_current_prices();
        
        assert!(prices.eth_usd > 0.0);
        assert!(prices.bnb_usd > 0.0);
        assert!(prices.btc_usd > 0.0);
    }

    #[test]
    fn test_check_price_breakout() {
        let market = MarketIntelligence::new();
        let alert = market.check_price_breakout("ETH", 3000.0);
        
        assert!(alert.is_some());
    }

    #[test]
    fn test_add_price_alert() {
        let mut market = MarketIntelligence::new();
        let alert = PriceAlert {
            asset: "ETH".to_string(),
            threshold: 2500.0,
            condition: AlertCondition::Above,
        };
        
        market.add_price_alert(alert);
        assert_eq!(market.price_alerts.len(), 1);
    }

    #[test]
    fn test_get_market_sentiment() {
        let market = MarketIntelligence::new();
        let sentiment = market.get_market_sentiment();
        
        assert!(matches!(
            sentiment,
            MarketSentiment::Bullish | MarketSentiment::Bearish | MarketSentiment::Neutral
        ));
    }

    #[test]
    fn test_analyze_trend() {
        let market = MarketIntelligence::new();
        let prices = vec![1800.0, 1850.0, 1900.0, 1950.0, 2000.0, 2050.0];
        let analysis = market.analyze_trend("ETH", &prices);
        
        assert_eq!(analysis.trend, Trend::Upward);
        assert!(analysis.strength > 0.0);
    }

    #[test]
    fn test_generate_market_insights() {
        let market = MarketIntelligence::new();
        let insights = market.generate_market_insights();
        
        assert!(!insights.is_empty());
    }

    #[test]
    fn test_educational_insight() {
        let market = MarketIntelligence::new();
        let insight = market.get_educational_insight("dip");
        
        assert!(!insight.is_empty());
    }
}
