//! Main Solidgate SDK client

use base64::{engine::general_purpose, Engine as _};

use crate::{
    api::{AlternativePaymentsApi, CardPaymentsApi, PricesApi, SubscriptionsApi, WebhooksApi},
    encryption::encrypt_cbc,
    entities::{MerchantData, PaymentIntentRequest},
    error::{Result, SolidgateError},
    request::SolidgateClient,
    signature::generate_signature,
};

/// Main Solidgate SDK client
///
/// This is the main entry point for interacting with the Solidgate API.
/// It provides access to all API sub-clients and utility methods.
#[derive(Debug, Clone)]
pub struct SolidgateSDK {
    merchant_id: String,
    private_key: String,
    http_client: SolidgateClient,
}

impl SolidgateSDK {
    /// Create a new Solidgate SDK instance
    ///
    /// # Arguments
    ///
    /// * `merchant_id` - Merchant ID from Solidgate
    /// * `private_key` - Private key for API authentication
    ///
    /// # Example
    ///
    /// ```
    /// use solidgate_mcp::SolidgateSDK;
    ///
    /// let sdk = SolidgateSDK::new("merchant123", "secret_key");
    /// ```
    pub fn new(merchant_id: impl Into<String>, private_key: impl Into<String>) -> Self {
        let merchant_id = merchant_id.into();
        let private_key = private_key.into();
        let http_client = SolidgateClient::new(&merchant_id, &private_key);

        Self {
            merchant_id,
            private_key,
            http_client,
        }
    }

    /// Get merchant ID
    pub fn merchant_id(&self) -> &str {
        &self.merchant_id
    }

    /// Get private key
    pub fn private_key(&self) -> &str {
        &self.private_key
    }

    /// Get the HTTP client for direct API access
    pub fn client(&self) -> &SolidgateClient {
        &self.http_client
    }

    // ==================== API Sub-clients ====================

    /// Get the Subscriptions API client
    ///
    /// # Example
    ///
    /// ```no_run
    /// use solidgate_mcp::SolidgateSDK;
    /// use uuid::Uuid;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let sdk = SolidgateSDK::new("merchant_id", "private_key_at_least_32_bytes!!");
    ///     let subscription_id = Uuid::new_v4();
    ///     let status = sdk.subscriptions().subscription_status(subscription_id).await;
    /// }
    /// ```
    pub fn subscriptions(&self) -> SubscriptionsApi {
        SubscriptionsApi::new(self.http_client.clone())
    }

    /// Get the Card Payments API client
    ///
    /// # Example
    ///
    /// ```no_run
    /// use solidgate_mcp::SolidgateSDK;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let sdk = SolidgateSDK::new("merchant_id", "private_key_at_least_32_bytes!!");
    ///     let status = sdk.card_payments().check_order_status("order-123").await;
    /// }
    /// ```
    pub fn card_payments(&self) -> CardPaymentsApi {
        CardPaymentsApi::new(self.http_client.clone())
    }

    /// Get the Alternative Payments API client (PayPal, UPI, etc.)
    ///
    /// # Example
    ///
    /// ```no_run
    /// use solidgate_mcp::SolidgateSDK;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let sdk = SolidgateSDK::new("merchant_id", "private_key_at_least_32_bytes!!");
    ///     let status = sdk.alternative_payments().check_order_status("order-123").await;
    /// }
    /// ```
    pub fn alternative_payments(&self) -> AlternativePaymentsApi {
        AlternativePaymentsApi::new(self.http_client.clone())
    }

    /// Get the Prices API client
    ///
    /// # Example
    ///
    /// ```no_run
    /// use solidgate_mcp::SolidgateSDK;
    /// use uuid::Uuid;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let sdk = SolidgateSDK::new("merchant_id", "private_key_at_least_32_bytes!!");
    ///     let product_id = Uuid::new_v4();
    ///     let exists = sdk.prices().product_exists(product_id).await;
    /// }
    /// ```
    pub fn prices(&self) -> PricesApi {
        PricesApi::new(self.http_client.clone())
    }

    /// Get the Webhooks API client
    ///
    /// # Example
    ///
    /// ```no_run
    /// use solidgate_mcp::SolidgateSDK;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let sdk = SolidgateSDK::new("merchant_id", "private_key_at_least_32_bytes!!");
    ///     let endpoints = sdk.webhooks().list_webhook_endpoints(None, None, None).await;
    /// }
    /// ```
    pub fn webhooks(&self) -> WebhooksApi {
        WebhooksApi::new(self.http_client.clone())
    }

    // ==================== Utility Methods ====================

    /// Form merchant data for payment form initialization
    ///
    /// This encrypts the payment intent request and generates the required signature
    /// for initializing the Solidgate payment form.
    ///
    /// # Arguments
    ///
    /// * `request` - Payment intent request with order details
    ///
    /// # Returns
    ///
    /// Merchant data containing encrypted payment intent, merchant ID, and signature
    ///
    /// # Example
    ///
    /// ```no_run
    /// use solidgate_mcp::{SolidgateSDK, PaymentIntentRequest, Platform};
    /// use uuid::Uuid;
    ///
    /// let sdk = SolidgateSDK::new("merchant123", "secret_key_at_least_32_bytes!!");
    /// let request = PaymentIntentRequest {
    ///     ip_address: "192.168.1.1".to_string(),
    ///     platform: Platform::Web,
    ///     order_id: Uuid::new_v4(),
    ///     order_description: "Test order".to_string(),
    ///     // ... other fields
    /// #   product_id: None,
    /// #   customer_account_id: None,
    /// #   customer_email: None,
    /// #   amount: None,
    /// #   currency: None,
    /// #   geo_country: None,
    /// #   purchase_country: None,
    /// #   language: None,
    /// #   force3ds: None,
    /// #   settle_interval: None,
    /// #   r#type: None,
    /// #   order_number: None,
    /// #   order_date: None,
    /// #   order_items: None,
    /// #   order_metadata: None,
    /// #   device: None,
    /// #   user_agent: None,
    /// #   verified: None,
    /// #   retry_attempt: None,
    /// #   geo_city: None,
    /// #   website: None,
    /// #   customer_phone: None,
    /// #   customer_first_name: None,
    /// #   customer_last_name: None,
    /// #   customer_date_of_birth: None,
    /// #   fraudulent: None,
    /// #   success_url: None,
    /// #   fail_url: None,
    /// #   transaction_source: None,
    /// #   traffic_source: None,
    /// #   apple_pay_merchant_name: None,
    /// #   apple_pay_merchant_domain: None,
    /// #   google_pay_merchant_id: None,
    /// #   google_pay_merchant_name: None,
    /// };
    ///
    /// let merchant_data = sdk.form_merchant_data(request).unwrap();
    /// ```
    pub fn form_merchant_data(&self, request: PaymentIntentRequest) -> Result<MerchantData> {
        // Serialize request to JSON bytes
        let request_bytes = serde_json::to_vec(&request)?;

        // Use first 32 bytes of private key as encryption key (AES-256)
        let secret_key = if self.private_key.len() >= 32 {
            &self.private_key.as_bytes()[..32]
        } else {
            return Err(SolidgateError::ConfigError(
                "Private key must be at least 32 bytes for AES-256 encryption".to_string(),
            ));
        };

        // Encrypt the request data
        let encrypted_data = encrypt_cbc(secret_key, &request_bytes)?;

        // Encode encrypted data as base64 URL-safe
        let encoded = general_purpose::URL_SAFE.encode(&encrypted_data);

        // Generate signature
        let signature =
            generate_signature(&self.merchant_id, &self.private_key, encoded.as_bytes());

        Ok(MerchantData {
            payment_intent: encoded,
            merchant: self.merchant_id.clone(),
            signature,
        })
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::entities::Platform;

    #[test]
    fn test_sdk_creation() {
        let sdk = SolidgateSDK::new("merchant123", "secret_key_at_least_32_bytes_long");
        assert_eq!(sdk.merchant_id(), "merchant123");
        assert_eq!(sdk.private_key(), "secret_key_at_least_32_bytes_long");
    }

    #[test]
    fn test_api_clients() {
        let sdk = SolidgateSDK::new("merchant123", "secret_key_at_least_32_bytes_long");

        // Just verify they can be created without panic
        let _ = sdk.subscriptions();
        let _ = sdk.card_payments();
        let _ = sdk.alternative_payments();
        let _ = sdk.prices();
        let _ = sdk.webhooks();
    }

    #[test]
    fn test_form_merchant_data() {
        let sdk = SolidgateSDK::new("merchant123", "secret_key_at_least_32_bytes_long");
        let request = PaymentIntentRequest {
            ip_address: "192.168.1.1".to_string(),
            platform: Platform::Web,
            order_id: Uuid::new_v4(),
            order_description: "Test order".to_string(),
            product_id: None,
            customer_account_id: None,
            customer_email: Some("test@example.com".to_string()),
            amount: Some(1000),
            currency: Some(crate::entities::Currency::Usd),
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

        let result = sdk.form_merchant_data(request);
        assert!(result.is_ok());

        let merchant_data = result.unwrap();
        assert_eq!(merchant_data.merchant, "merchant123");
        assert!(!merchant_data.payment_intent.is_empty());
        assert!(!merchant_data.signature.is_empty());

        // Verify payment_intent is valid base64
        assert!(general_purpose::URL_SAFE
            .decode(&merchant_data.payment_intent)
            .is_ok());
    }

    #[test]
    fn test_form_merchant_data_short_key() {
        let sdk = SolidgateSDK::new("merchant123", "short_key");
        let request = PaymentIntentRequest {
            ip_address: "192.168.1.1".to_string(),
            platform: Platform::Web,
            order_id: Uuid::new_v4(),
            order_description: "Test order".to_string(),
            product_id: None,
            customer_account_id: None,
            customer_email: None,
            amount: None,
            currency: None,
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

        let result = sdk.form_merchant_data(request);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SolidgateError::ConfigError(_)
        ));
    }
}
