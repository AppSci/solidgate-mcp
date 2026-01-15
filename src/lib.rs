//! Solidgate SDK for Rust
//!
//! This crate provides a Rust implementation of the Solidgate payment gateway API.
//!
//! # Features
//!
//! - Payment intent encryption for form integration
//! - HMAC-SHA512 signature generation
//! - AES-256-CBC encryption
//! - Type-safe request/response handling
//! - Async/await support with tokio
//! - Full API coverage: Subscriptions, Card Payments, Alternative Payments, Prices, Webhooks
//!
//! # Example - Payment Intent
//!
//! ```no_run
//! use solidgate_mcp::{SolidgateSDK, PaymentIntentRequest, Platform};
//! use uuid::Uuid;
//!
//! let sdk = SolidgateSDK::new("merchant_id", "private_key_at_least_32_bytes");
//!
//! let request = PaymentIntentRequest {
//!     ip_address: "192.168.1.1".to_string(),
//!     platform: Platform::Web,
//!     order_id: Uuid::new_v4(),
//!     order_description: "Test order".to_string(),
//!     // ... other fields
//! #   product_id: None,
//! #   customer_account_id: None,
//! #   customer_email: None,
//! #   amount: None,
//! #   currency: None,
//! #   geo_country: None,
//! #   purchase_country: None,
//! #   language: None,
//! #   force3ds: None,
//! #   settle_interval: None,
//! #   r#type: None,
//! #   order_number: None,
//! #   order_date: None,
//! #   order_items: None,
//! #   order_metadata: None,
//! #   device: None,
//! #   user_agent: None,
//! #   verified: None,
//! #   retry_attempt: None,
//! #   geo_city: None,
//! #   website: None,
//! #   customer_phone: None,
//! #   customer_first_name: None,
//! #   customer_last_name: None,
//! #   customer_date_of_birth: None,
//! #   fraudulent: None,
//! #   success_url: None,
//! #   fail_url: None,
//! #   transaction_source: None,
//! #   traffic_source: None,
//! #   apple_pay_merchant_name: None,
//! #   apple_pay_merchant_domain: None,
//! #   google_pay_merchant_id: None,
//! #   google_pay_merchant_name: None,
//! };
//!
//! let merchant_data = sdk.form_merchant_data(request).unwrap();
//! // Use merchant_data to initialize payment form
//! ```
//!
//! # Example - API Usage
//!
//! ```no_run
//! use solidgate_mcp::{SolidgateSDK, CancelSubscriptionCode};
//! use uuid::Uuid;
//!
//! #[tokio::main]
//! async fn main() {
//!     let sdk = SolidgateSDK::new("merchant_id", "private_key_at_least_32_bytes");
//!     
//!     // Get subscription status
//!     let subscription_id = Uuid::new_v4();
//!     let status = sdk.subscriptions().subscription_status(subscription_id).await;
//!     
//!     // Cancel a subscription
//!     let result = sdk.subscriptions().cancel_subscription(
//!         subscription_id,
//!         false,
//!         CancelSubscriptionCode::CustomerRequest,
//!     ).await;
//! }
//! ```

pub mod api;
pub mod client;
pub mod encryption;
pub mod entities;
pub mod error;
pub mod mcp;
pub mod request;
pub mod signature;

// Re-export main types
pub use client::SolidgateSDK;
pub use entities::*;
pub use error::{Result, SolidgateError};
pub use request::SolidgateClient;

// Re-export API types
pub use api::{AlternativePaymentsApi, CardPaymentsApi, PricesApi, SubscriptionsApi, WebhooksApi};
