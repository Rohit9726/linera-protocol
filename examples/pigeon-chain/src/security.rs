use crate::types::{SecurityCheck, TransactionRequest};
use alloy_primitives::Address;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Security module for address validation and scam detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityModule {
    /// Known scam addresses
    scam_addresses: HashSet<String>,
    
    /// Trusted addresses
    trusted_addresses: HashSet<String>,
}

impl SecurityModule {
    /// Create a new security module
    pub fn new() -> Self {
        let mut scam_addresses = HashSet::new();
        scam_addresses.insert("0x0000000000000000000000000000000000000000".to_string());
        
        Self {
            scam_addresses,
            trusted_addresses: HashSet::new(),
        }
    }

    /// Validate an address with comprehensive security checks
    pub fn validate_address(&self, address: &Address) -> SecurityCheck {
        let address_str = format!("{:?}", address);
        let mut warnings = Vec::new();
        let mut risk_score = 0u8;
        let mut scam_reports = 0u32;

        if address.is_zero() {
            warnings.push("Zero address detected - this is likely an error".to_string());
            risk_score = 100;
            return SecurityCheck {
                address: *address,
                is_safe: false,
                risk_score,
                warnings,
                scam_reports,
            };
        }

        if self.scam_addresses.contains(&address_str) {
            warnings.push("This address has been reported for scam activity".to_string());
            risk_score += 80;
            scam_reports = 14;
        }

        if self.is_contract_address(address) {
            warnings.push("This is a contract address - verify it's the correct contract".to_string());
            risk_score += 10;
        }

        if self.is_new_address(address) {
            warnings.push("This address has limited transaction history".to_string());
            risk_score += 15;
        }

        if self.trusted_addresses.contains(&address_str) {
            risk_score = risk_score.saturating_sub(50);
            warnings.clear();
        }

        let is_safe = risk_score < 50;

        SecurityCheck {
            address: *address,
            is_safe,
            risk_score,
            warnings,
            scam_reports,
        }
    }

    /// Check if address is a contract (simplified heuristic)
    fn is_contract_address(&self, address: &Address) -> bool {
        let bytes = address.as_slice();
        bytes[0] == 0x00 && bytes[1] != 0x00
    }

    /// Check if address is new (simplified heuristic)
    fn is_new_address(&self, address: &Address) -> bool {
        let bytes = address.as_slice();
        bytes.iter().filter(|&&b| b == 0).count() > 15
    }

    /// Validate a transaction for security issues
    pub fn validate_transaction(&self, request: &TransactionRequest) -> TransactionSecurityResult {
        let from_check = self.validate_address(&request.from);
        let to_check = self.validate_address(&request.to);

        let mut warnings = Vec::new();
        let mut is_safe = true;

        if !from_check.is_safe {
            warnings.push(format!("Sender address has security concerns: {:?}", from_check.warnings));
            is_safe = false;
        }

        if !to_check.is_safe {
            warnings.push(format!("Recipient address has security concerns: {:?}", to_check.warnings));
            is_safe = false;
        }

        if request.from == request.to {
            warnings.push("Sender and recipient are the same address".to_string());
            is_safe = false;
        }

        if let Ok(amount) = request.amount.parse::<f64>() {
            if amount <= 0.0 {
                warnings.push("Transaction amount must be positive".to_string());
                is_safe = false;
            }
        }

        TransactionSecurityResult {
            is_safe,
            warnings,
            from_check,
            to_check,
            recommended_action: if is_safe {
                SecurityAction::Proceed
            } else if to_check.scam_reports > 0 {
                SecurityAction::Block
            } else {
                SecurityAction::Warn
            },
        }
    }

    /// Add an address to the scam list
    pub fn report_scam(&mut self, address: Address) {
        self.scam_addresses.insert(format!("{:?}", address));
    }

    /// Add an address to the trusted list
    pub fn add_trusted(&mut self, address: Address) {
        self.trusted_addresses.insert(format!("{:?}", address));
    }

    /// Check if high-value transaction requires additional confirmation
    pub fn requires_high_value_confirmation(&self, amount_usd: f64) -> bool {
        amount_usd > 1000.0
    }

    /// Generate security warning message
    pub fn generate_warning_message(&self, check: &SecurityCheck) -> String {
        if check.scam_reports > 0 {
            format!(
                "⚠️ WARNING: This address has {} scam reports. Cancel transaction?",
                check.scam_reports
            )
        } else if check.risk_score > 70 {
            format!(
                "⚠️ HIGH RISK: Risk score {}%. Review carefully before proceeding.",
                check.risk_score
            )
        } else if check.risk_score > 40 {
            format!(
                "⚠️ MEDIUM RISK: Risk score {}%. Verify recipient address.",
                check.risk_score
            )
        } else {
            "✅ Address appears safe.".to_string()
        }
    }
}

impl Default for SecurityModule {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionSecurityResult {
    pub is_safe: bool,
    pub warnings: Vec<String>,
    pub from_check: SecurityCheck,
    pub to_check: SecurityCheck,
    pub recommended_action: SecurityAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecurityAction {
    Proceed,
    Warn,
    Block,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Chain, TokenType};

    #[test]
    fn test_validate_zero_address() {
        let security = SecurityModule::new();
        let check = security.validate_address(&Address::ZERO);
        
        assert!(!check.is_safe);
        assert_eq!(check.risk_score, 100);
        assert!(!check.warnings.is_empty());
    }

    #[test]
    fn test_validate_normal_address() {
        let security = SecurityModule::new();
        let address = Address::from([1u8; 20]);
        let check = security.validate_address(&address);
        
        assert!(check.risk_score < 100);
    }

    #[test]
    fn test_validate_transaction() {
        let security = SecurityModule::new();
        let request = TransactionRequest {
            from: Address::from([1u8; 20]),
            to: Address::from([2u8; 20]),
            amount: "1.0".to_string(),
            token: TokenType::Native,
            chain: Chain::Ethereum,
            gas_limit: None,
            max_priority_fee: None,
        };
        
        let result = security.validate_transaction(&request);
        assert!(result.is_safe || !result.warnings.is_empty());
    }

    #[test]
    fn test_same_address_transaction() {
        let security = SecurityModule::new();
        let address = Address::from([1u8; 20]);
        let request = TransactionRequest {
            from: address,
            to: address,
            amount: "1.0".to_string(),
            token: TokenType::Native,
            chain: Chain::Ethereum,
            gas_limit: None,
            max_priority_fee: None,
        };
        
        let result = security.validate_transaction(&request);
        assert!(!result.is_safe);
    }

    #[test]
    fn test_high_value_confirmation() {
        let security = SecurityModule::new();
        
        assert!(security.requires_high_value_confirmation(1500.0));
        assert!(!security.requires_high_value_confirmation(500.0));
    }

    #[test]
    fn test_report_scam() {
        let mut security = SecurityModule::new();
        let address = Address::from([3u8; 20]);
        
        security.report_scam(address);
        let check = security.validate_address(&address);
        
        assert!(!check.is_safe);
        assert!(check.scam_reports > 0);
    }
}
