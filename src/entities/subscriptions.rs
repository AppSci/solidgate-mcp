//! Subscription-related entities

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Amount, Currency, SolidTime};

/// Subscription status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionStatus {
    Pending,
    Active,
    Cancelled,
    Redemption,
    Paused,
    Expired,
}

/// Cancel subscription code
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CancelSubscriptionCode {
    #[serde(rename = "8.14")]
    CustomerRequest,
    #[serde(rename = "8.11")]
    TokenRevokedByCustomer,
    #[serde(rename = "8.10")]
    TokenHasExpired,
    #[serde(rename = "8.09")]
    FailedRedemption,
    #[serde(rename = "8.06")]
    SupportRequest,
    #[serde(rename = "0.00")]
    BackendRequest,
}

/// Subscription
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: Uuid,
    pub started_at: SolidTime,
    #[serde(default)]
    pub expired_at: Option<SolidTime>,
    #[serde(default)]
    pub next_charge_at: Option<SolidTime>,
    #[serde(default)]
    pub cancelled_at: Option<SolidTime>,
    #[serde(default)]
    pub trial: bool,
    #[serde(default)]
    pub cancel_code: Option<CancelSubscriptionCode>,
    #[serde(default)]
    pub cancel_message: Option<String>,
    pub payment_type: String,
    pub status: SubscriptionStatus,
    pub customer: SubscriptionCustomer,
    /// Pause info - may be null or empty object from API
    #[serde(default)]
    pub pause: Option<SubscriptionPause>,
}

/// Subscription customer info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionCustomer {
    pub customer_account_id: Uuid,
    pub customer_email: String,
}

/// Subscription pause info
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionPause {
    #[serde(default)]
    pub from_date: Option<SolidTime>,
    #[serde(default)]
    pub to_date: Option<SolidTime>,
}

// Request/Response types

/// Switch subscription product request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchSubscriptionRequest {
    pub subscription_id: Uuid,
    pub new_product_id: Uuid,
}

/// Switch subscription response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchSubscriptionResponse {}

/// List subscriptions by customer request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionListByCustomerRequest {
    pub customer_account_id: String,
}

/// List subscriptions by customer response
pub type SubscriptionListByCustomerResponse = std::collections::HashMap<String, Subscription>;

/// Update subscription token request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionUpdateTokenRequest {
    pub subscription_id: Uuid,
    pub token: String,
}

/// Subscription status request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusRequest {
    pub subscription_id: Uuid,
}

/// Subscription status response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusResponse {
    pub subscription: SubscriptionStatusSubscription,
    pub product: SubscriptionStatusProduct,
    pub customer: SubscriptionStatusCustomer,
    pub invoices: std::collections::HashMap<String, SubscriptionStatusInvoice>,
}

/// Subscription status subscription details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusSubscription {
    pub id: Uuid,
    #[serde(default)]
    pub started_at: Option<SolidTime>,
    #[serde(default)]
    pub expired_at: Option<SolidTime>,
    #[serde(default)]
    pub next_charge_at: Option<SolidTime>,
    #[serde(default)]
    pub cancelled_at: Option<SolidTime>,
    #[serde(default)]
    pub trial: bool,
    #[serde(default)]
    pub cancel_code: Option<String>,
    #[serde(default)]
    pub cancel_message: Option<String>,
    #[serde(default)]
    pub payment_type: Option<String>,
    pub status: SubscriptionStatus,
    #[serde(default)]
    pub pause: Option<SubscriptionStatusPause>,
    #[serde(default)]
    pub cancellation_requested_at: Option<SolidTime>,
}

/// Subscription pause details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusPause {
    pub from_date: SolidTime,
    pub to_date: Option<SolidTime>,
}

/// Subscription product details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusProduct {
    pub id: Uuid,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub amount: Amount,
    #[serde(default)]
    pub currency: Option<Currency>,
    #[serde(default)]
    pub trial: bool,
    #[serde(default)]
    pub payment_action: Option<String>,
    #[serde(default)]
    pub trial_period: i32,
    #[serde(default)]
    pub trial_amount: Amount,
    #[serde(default)]
    pub trial_currency: Option<Currency>,
}

/// Subscription customer details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusCustomer {
    pub customer_account_id: Uuid,
    #[serde(default)]
    pub customer_email: String,
}

/// Subscription invoice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusInvoice {
    pub id: Uuid,
    #[serde(default)]
    pub amount: Amount,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created_at: Option<SolidTime>,
    #[serde(default)]
    pub updated_at: Option<SolidTime>,
    #[serde(default)]
    pub billing_period_started_at: Option<SolidTime>,
    #[serde(default)]
    pub billing_period_ended_at: Option<SolidTime>,
    #[serde(default)]
    pub subscription_term_number: Option<i32>,
    #[serde(default)]
    pub orders: std::collections::HashMap<String, SubscriptionStatusInvoiceOrder>,
}

/// Invoice order details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionStatusInvoiceOrder {
    pub id: Uuid,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub amount: Amount,
    #[serde(default)]
    pub created_at: Option<SolidTime>,
    #[serde(default)]
    pub processed_at: Option<SolidTime>,
    #[serde(default)]
    pub operation: String,
    #[serde(default)]
    pub retry_attempt: Option<i32>,
    #[serde(default)]
    pub payment_details: Option<SubscriptionStatusInvoiceOrderPaymentDetails>,
}

/// Invoice order payment details
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubscriptionStatusInvoiceOrderPaymentDetails {
    #[serde(default)]
    pub payer_email: Option<String>,
    #[serde(default)]
    pub invoice_id: Option<String>,
}

/// Cancel subscription request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelSubscriptionRequest {
    pub subscription_id: Uuid,
    pub force: bool,
    pub cancel_code: CancelSubscriptionCode,
}

/// Cancel subscription response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelSubscriptionResponse {
    pub status: String,
}

/// Restore subscription request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreSubscriptionRequest {
    pub subscription_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expired_at: Option<SolidTime>,
}

/// Restore subscription response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreSubscriptionResponse {
    pub status: String,
}

/// Pause subscription request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PauseSubscriptionRequest {
    pub start_point: PausePoint,
    pub stop_point: PausePoint,
}

/// Pause point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PausePoint {
    pub r#type: String,
    pub date: SolidTime,
}

/// Pause subscription response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PauseSubscriptionResponse {
    pub pause: SubscriptionStatusPause,
    pub id: Uuid,
    pub status: SubscriptionPauseStatus,
}

/// Subscription pause status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionPauseStatus {
    Active,
    Paused,
}

/// Remove pause response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemovePauseResponse {
    pub id: Uuid,
    pub status: SubscriptionPauseStatus,
}

/// Update subscription request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSubscriptionRequest {
    pub id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_code: Option<String>,
}

/// Update subscription response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSubscriptionResponse {}

/// Subscription invoices request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionInvoicesRequest {
    pub subscription_id: Uuid,
}

/// Subscription invoices response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionInvoicesResponse {
    pub data: Vec<SubscriptionListInvoices>,
}

/// Subscription list invoice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionListInvoices {
    pub id: Uuid,
    pub amount: Amount,
    pub status: String,
    pub created_at: SolidTime,
    pub updated_at: SolidTime,
    pub billing_period_started_at: Option<SolidTime>,
    pub billing_period_ended_at: Option<SolidTime>,
    pub subscription_term_number: Option<i32>,
}

/// Invoice orders request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceOrdersRequest {
    pub invoice_id: Uuid,
}

/// Invoice orders response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceOrdersResponse {
    pub data: Vec<SubscriptionStatusInvoiceOrder>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subscription_status_serialization() {
        let status = SubscriptionStatus::Active;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#""active""#);
    }

    #[test]
    fn test_cancel_code_serialization() {
        let code = CancelSubscriptionCode::CustomerRequest;
        let json = serde_json::to_string(&code).unwrap();
        assert_eq!(json, r#""8.14""#);
    }

    #[test]
    fn test_pause_status_serialization() {
        let status = SubscriptionPauseStatus::Paused;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#""paused""#);
    }
}
