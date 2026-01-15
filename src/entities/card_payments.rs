//! Card payment-related entities

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use super::{Amount, Platform, SolidTime};

/// Card recurring request type
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardRecurringType {
    #[default]
    Charge,
    Auth,
}

/// Card recurring payment type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardRecurringPaymentType {
    #[serde(rename = "1-click")]
    OneClick,
    Recurring,
    Retry,
    Installment,
    Rebill,
}

/// Settle interval for recurring auth (in hours)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SettleInterval(pub i32);

impl SettleInterval {
    /// 3 days (72 hours)
    pub const THREE_DAYS: Self = Self(72);
}

/// Order metadata
pub type OrderMetadata = HashMap<String, String>;

/// Card recurring request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardRecurringRequest {
    pub amount: Amount,
    pub currency: String,
    pub order_id: Uuid,
    pub order_description: String,
    #[serde(default)]
    pub r#type: CardRecurringType,
    /// Mandatory if type is "auth"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle_interval: Option<SettleInterval>,
    #[serde(default)]
    pub force3ds: bool,
    pub recurring_token: String,
    pub customer_email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_account_id: Option<Uuid>,
    pub ip_address: String,
    pub platform: Platform,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub order_metadata: OrderMetadata,
    pub payment_type: CardRecurringPaymentType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_url: Option<String>,
}

/// Card recurring response (alias for OrderStatusWebhook)
pub type CardRecurringResponse = OrderStatusWebhook;

/// Check order status request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckOrderStatusRequest {
    pub order_id: String,
}

/// Check card order status response (alias for OrderStatusWebhook)
pub type CheckCardOrderStatusResponse = OrderStatusWebhook;

/// Order status from webhook/API
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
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

impl OrderStatus {
    pub fn is_approved(&self) -> bool {
        matches!(self, Self::Approved)
    }

    pub fn is_declined(&self) -> bool {
        matches!(self, Self::Declined)
    }

    pub fn is_success(&self) -> bool {
        matches!(
            self,
            Self::Approved | Self::AuthOk | Self::SettleOk | Self::PartialSettled
        )
    }
}

/// Order payment type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OrderPaymentType {
    #[serde(rename = "1-click")]
    OneClick,
    Recurring,
    Retry,
    Installment,
    Rebill,
    Moto,
}

/// Transaction operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TransactionOperation {
    Pay,
    Recurring,
    RecurringAuth,
    Refund,
    Resign,
    ResignAuth,
    Auth,
    Settle,
    Void,
    ApplePay,
    GooglePay,
}

/// Transaction status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransactionStatus {
    Created,
    SettlePending,
    Processing,
    Success,
    Fail,
    Verify,
}

/// 3DS flow type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThreeDsFlow {
    Frictionless,
    Challenge,
    None,
    Unspecified,
}

/// AVS result
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvsResult {
    Matched,
    PartiallyMatched,
    NotMatched,
    Unsupported,
    Unavailable,
    Unknown,
}

/// CVV result
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CvvResult {
    Matched,
    NotMatched,
    NotChecked,
    Unavailable,
    Unknown,
}

/// Order status webhook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusWebhook {
    pub order: OrderStatusOrder,
    #[serde(default)]
    pub order_metadata: OrderMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction: Option<OrderStatusTransaction>,
    #[serde(default)]
    pub transactions: HashMap<String, OrderStatusTransaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_url: Option<String>,
    #[serde(default)]
    pub chargebacks: HashMap<String, OrderStatusChargeback>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_info: Option<OrderStatusDeviceInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_adviser: Option<OrderStatusPaymentAdviser>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<OrderStatusError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing: Option<OrderStatusRouting>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_ds: Option<OrderStatusThreeDs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_result: Option<OrderStatusVerificationResult>,
}

impl OrderStatusWebhook {
    pub fn get_order_id(&self) -> Uuid {
        self.order.order_id
    }

    pub fn get_most_recent_transaction(&self) -> Option<&OrderStatusTransaction> {
        self.transactions
            .values()
            .max_by_key(|t| t.created_at.0.timestamp())
    }
}

/// Order status order details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusOrder {
    pub order_id: Uuid,
    pub amount: Amount,
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing_amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing_currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refunded_amount: Option<Amount>,
    pub status: OrderStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_account_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fraudulent: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descriptor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_type: Option<OrderPaymentType>,
}

/// Order status transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusTransaction {
    pub id: String,
    pub amount: Amount,
    pub currency: String,
    pub status: TransactionStatus,
    pub operation: TransactionOperation,
    pub created_at: SolidTime,
    pub updated_at: SolidTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descriptor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<TransactionCard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_token: Option<TransactionCardToken>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_reason_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_details: Option<TransactionBillingDetails>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<TransactionError>,
}

/// Transaction card details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionCard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_exp_month: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_exp_year: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_holder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

/// Transaction card token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionCardToken {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Transaction billing details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionBillingDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
}

/// Transaction error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionError {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(default)]
    pub messages: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_message_for_user: Option<String>,
}

/// Order status error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusError {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_message_for_user: Option<String>,
}

/// Order status device info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusDeviceInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

/// Order status payment adviser
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusPaymentAdviser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advise: Option<String>,
}

/// Order status routing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusRouting {
    #[serde(default)]
    pub cascade_steps: Vec<RoutingCascadeStep>,
}

/// Routing cascade step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingCascadeStep {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cascade_number: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid_descriptor: Option<String>,
}

/// Order status 3DS info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusThreeDs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eci: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<ThreeDsFlow>,
}

/// Order status verification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusVerificationResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avs_result: Option<AvsResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvv_result: Option<CvvResult>,
}

/// Chargeback status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargebackStatus {
    InProgress,
    DocumentSent,
    Reversed,
    Accepted,
    Resolved,
    ResolvedReversal,
}

/// Chargeback type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargebackType {
    #[serde(rename = "1st_chb")]
    FirstChargeback,
    #[serde(rename = "2nd_chb")]
    SecondChargeback,
    Arbitration,
}

/// Order status chargeback
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderStatusChargeback {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ChargebackStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ChargebackType>,
    #[serde(default)]
    pub chargeback_flow: HashMap<String, ChargebackFlow>,
}

/// Chargeback flow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChargebackFlow {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_amount: Option<Amount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ChargebackStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arn_code: Option<String>,
}

/// Refund card order request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundCardOrderRequest {
    pub order_id: Uuid,
    pub amount: Amount,
}

/// Refund card order response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundCardOrderResponse {}

/// Void card order request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoidCardOrderRequest {
    pub order_id: Uuid,
}

/// Void order response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoidOrderResponse {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_status_serialization() {
        let status = OrderStatus::Approved;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#""approved""#);
    }

    #[test]
    fn test_order_status_3ds_verify() {
        let status = OrderStatus::ThreeDsVerify;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#""3ds_verify""#);
    }

    #[test]
    fn test_transaction_operation_serialization() {
        let op = TransactionOperation::RecurringAuth;
        let json = serde_json::to_string(&op).unwrap();
        assert_eq!(json, r#""recurring-auth""#);
    }

    #[test]
    fn test_card_recurring_type_default() {
        let t = CardRecurringType::default();
        assert_eq!(t, CardRecurringType::Charge);
    }
}
