//! Payment intent entities for Solidgate form integration

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Amount, Currency, OrderMetadata, Platform, SolidTime};

/// Payment intent request for creating encrypted merchant data
///
/// See: https://docs.solidgate.com/payments/integrate/payment-form/create-your-payment-form/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentIntentRequest {
    pub ip_address: String,
    pub platform: Platform,
    pub order_id: Uuid,
    pub order_description: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_account_id: Option<Uuid>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Currency>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo_country: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_country: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub force3ds: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_interval: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_number: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_date: Option<SolidTime>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_items: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_metadata: Option<OrderMetadata>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_attempt: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo_city: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_phone: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_first_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_last_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_date_of_birth: Option<SolidTime>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fraudulent: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_url: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_url: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_source: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_source: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub apple_pay_merchant_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub apple_pay_merchant_domain: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_pay_merchant_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_pay_merchant_name: Option<String>,
}

/// Merchant data for payment form initialization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerchantData {
    /// Encrypted payment intent (base64 URL encoded)
    pub payment_intent: String,
    /// Merchant ID
    pub merchant: String,
    /// HMAC signature
    pub signature: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_intent_request_serialization() {
        let req = PaymentIntentRequest {
            ip_address: "192.168.1.1".to_string(),
            platform: Platform::Web,
            order_id: Uuid::new_v4(),
            order_description: "Test order".to_string(),
            product_id: None,
            customer_account_id: None,
            customer_email: Some("test@example.com".to_string()),
            amount: Some(1000),
            currency: Some(Currency::Usd),
            geo_country: None,
            purchase_country: None,
            language: None,
            force3ds: None,
            settle_interval: None,
            r#type: None,
            order_number: None,
            order_date: None,
            order_items: None,
            order_metadata: None,
            device: None,
            user_agent: None,
            verified: None,
            retry_attempt: None,
            geo_city: None,
            website: None,
            customer_phone: None,
            customer_first_name: None,
            customer_last_name: None,
            customer_date_of_birth: None,
            fraudulent: None,
            success_url: None,
            fail_url: None,
            transaction_source: None,
            traffic_source: None,
            apple_pay_merchant_name: None,
            apple_pay_merchant_domain: None,
            google_pay_merchant_id: None,
            google_pay_merchant_name: None,
        };

        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("ip_address"));
        assert!(json.contains("platform"));
        assert!(json.contains("WEB"));
        // Optional fields should not be present
        assert!(!json.contains("product_id"));
    }

    #[test]
    fn test_merchant_data_serialization() {
        let data = MerchantData {
            payment_intent: "encrypted_data".to_string(),
            merchant: "merchant123".to_string(),
            signature: "signature_hash".to_string(),
        };

        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("payment_intent"));
        assert!(json.contains("merchant"));
        assert!(json.contains("signature"));
    }
}
