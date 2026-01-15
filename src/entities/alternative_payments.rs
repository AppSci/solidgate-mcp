//! Alternative payment-related entities (PayPal, UPI, etc.)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use super::card_payments::OrderMetadata;
use super::{Amount, Platform, SolidTime};

/// Payment method
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Paypal,
    #[serde(rename = "paypal-vault")]
    PaypalVault,
    Upi,
    ApplePay,
    GooglePay,
    Card,
}

/// Alternative recurring request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeRecurringRequest {
    pub amount: Amount,
    pub currency: String,
    pub order_id: Uuid,
    pub order_description: String,
    pub customer_email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_account_id: Option<Uuid>,
    pub ip_address: String,
    pub platform: Platform,
    pub token: String,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub order_metadata: OrderMetadata,
}

/// Alternative recurring response (alias for AlternativeOrderStatusWebhook)
pub type AlternativeRecurringResponse = AlternativeOrderStatusWebhook;

/// Check alternative order status request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckAlternativeOrderStatusRequest {
    pub order_id: String,
}

/// Check alternative order status response (alias for AlternativeOrderStatusWebhook)
pub type CheckAlternativeOrderStatusResponse = AlternativeOrderStatusWebhook;

/// Alternative order status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlternativeOrderStatus {
    Created,
    Processing,
    #[serde(rename = "3ds_verify")]
    ThreeDsVerify,
    SettlePending,
    Approved,
    Declined,
    Refunded,
    AuthOk,
    AuthFailed,
    SettleOk,
    PartialSettled,
    VoidOk,
}

impl AlternativeOrderStatus {
    pub fn is_approved(&self) -> bool {
        matches!(self, Self::Approved)
    }

    pub fn is_declined(&self) -> bool {
        matches!(self, Self::Declined)
    }
}

/// Alternative transaction status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlternativeTransactionStatus {
    Created,
    SettlePending,
    Processing,
    Success,
    Fail,
    Verify,
}

/// Alternative transaction type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlternativeTransactionType {
    Pay,
    Recurring,
    Refund,
}

/// Alternative order status webhook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderStatusWebhook {
    pub order: AlternativeOrderStatusOrder,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<AlternativeOrderStatusError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_form: Option<AlternativeOrderStatusPayForm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_token: Option<AlternativeOrderStatusCardToken>,
    #[serde(default)]
    pub transactions: Vec<AlternativeOrderStatusTransaction>,
    #[serde(default)]
    pub order_metadata: OrderMetadata,
}

impl AlternativeOrderStatusWebhook {
    pub fn customer_email(&self) -> &str {
        &self.order.customer_email
    }
}

/// Alternative order status order details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderStatusOrder {
    pub order_id: Uuid,
    pub amount: Amount,
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing_amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing_currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_currency: Option<String>,
    pub status: AlternativeOrderStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<PaymentMethod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<Uuid>,
    pub customer_email: String,
    pub created_at: SolidTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    pub updated_at: SolidTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_data: Option<AlternativeOrderProviderData>,
}

/// Alternative order provider data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderProviderData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payer: Option<AlternativeOrderPayer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<AlternativeOrderBillingAddress>,
}

/// Alternative order payer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderPayer {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// Alternative order billing address
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderBillingAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_1: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_2: Option<String>,
}

/// Alternative order status error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderStatusError {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_message_for_user: Option<String>,
}

/// Alternative order status pay form
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderStatusPayForm {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Alternative order status card token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderStatusCardToken {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_brand: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_bank: Option<String>,
}

/// Alternative order status transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternativeOrderStatusTransaction {
    pub id: String,
    pub amount: Amount,
    pub currency: String,
    pub status: AlternativeTransactionStatus,
    pub r#type: AlternativeTransactionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    pub created_at: SolidTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_reason_code: Option<String>,
}

/// Init payment PayPal request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitPaymentPaypalRequest {
    pub order_id: String,
    pub amount: Amount,
    pub currency: String,
    pub order_description: String,
    pub customer_email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_account_id: Option<String>,
    pub ip_address: String,
    pub platform: Platform,
    pub payment_method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_url: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub order_metadata: OrderMetadata,
}

/// Init payment UPI request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitPaymentUpiRequest {
    pub order_id: String,
    pub amount: Amount,
    pub currency: String,
    pub order_description: String,
    pub customer_email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_account_id: Option<String>,
    pub ip_address: String,
    pub platform: Platform,
    pub payment_method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_url: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub order_metadata: OrderMetadata,
}

/// Init payment APM response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitPaymentApmResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<InitPaymentApmOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_form: Option<InitPaymentApmPayForm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<AlternativeOrderStatusError>,
}

/// Init payment APM order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitPaymentApmOrder {
    pub order_id: String,
    pub status: AlternativeOrderStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Init payment APM pay form
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitPaymentApmPayForm {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
}

/// Refund alternative order request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundAlternativeOrderRequest {
    pub order_id: Uuid,
    pub amount: Amount,
}

/// Refund alternative order response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundAlternativeOrderResponse {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_method_serialization() {
        let method = PaymentMethod::Paypal;
        let json = serde_json::to_string(&method).unwrap();
        assert_eq!(json, r#""paypal""#);
    }

    #[test]
    fn test_payment_method_paypal_vault() {
        let method = PaymentMethod::PaypalVault;
        let json = serde_json::to_string(&method).unwrap();
        assert_eq!(json, r#""paypal-vault""#);
    }

    #[test]
    fn test_alternative_order_status_serialization() {
        let status = AlternativeOrderStatus::Approved;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#""approved""#);
    }

    #[test]
    fn test_alternative_transaction_type_serialization() {
        let t = AlternativeTransactionType::Recurring;
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(json, r#""recurring""#);
    }
}
