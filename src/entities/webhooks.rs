//! Webhook-related entities

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Webhook event type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventType {
    #[serde(rename = "card_gate.order.updated")]
    CardGateOrderUpdated,
    #[serde(rename = "card_gate.chargeback.received")]
    CardGateChargebackReceived,
    #[serde(rename = "card_gate.fraud_alert.received")]
    CardGateFraudAlertReceived,
    #[serde(rename = "card_gate.prevention_alert.received")]
    CardGatePreventionAlertReceived,
    #[serde(rename = "subscription.updated")]
    SubscriptionUpdated,
    #[serde(rename = "subscription.updated.v2")]
    SubscriptionUpdatedV2,
    #[serde(rename = "alt_gate.order.updated")]
    AltGateOrderUpdated,
    #[serde(rename = "alt_gate.chargeback.received")]
    AltGateChargebackReceived,
    #[serde(rename = "alt_gate.paypal_dispute.received")]
    AltGatePaypalDisputeReceived,
    #[serde(rename = "card.network_token.created")]
    CardNetworkTokenCreated,
    #[serde(rename = "card.network_token.updated")]
    CardNetworkTokenUpdated,
    #[serde(rename = "taxer.tax.calculated")]
    TaxerTaxCalculated,
}

/// Endpoint event type (higher level grouping)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndpointEventType {
    UpdatedCardOrder,
    CreatedNetworkToken,
    UpdatedNetworkToken,
    ReceivedDispute,
    ReceivedPreventionAlert,
    ReceivedFraudAlert,
    UpdatedAlternativeOrder,
    ReceivedPaypalDispute,
    ReceivedAlternativePreventionAlert,
    ReceivedCalculatedTax,
    SubscriptionUpdates,
    SubscriptionUpdatesV2,
}

impl EndpointEventType {
    /// Get the API version for this event type
    pub fn api_version(&self) -> i32 {
        match self {
            Self::SubscriptionUpdatesV2 => 2,
            _ => 1,
        }
    }

    /// Get the event types for this endpoint event type
    pub fn event_types(&self) -> Vec<EventType> {
        match self {
            Self::UpdatedCardOrder => vec![EventType::CardGateOrderUpdated],
            Self::ReceivedDispute => vec![EventType::CardGateChargebackReceived],
            Self::CreatedNetworkToken => vec![EventType::CardNetworkTokenCreated],
            Self::UpdatedNetworkToken => vec![EventType::CardNetworkTokenUpdated],
            Self::ReceivedPreventionAlert => vec![EventType::CardGatePreventionAlertReceived],
            Self::ReceivedFraudAlert => vec![EventType::CardGateFraudAlertReceived],
            Self::UpdatedAlternativeOrder => vec![EventType::AltGateOrderUpdated],
            Self::ReceivedPaypalDispute => vec![EventType::AltGatePaypalDisputeReceived],
            Self::ReceivedAlternativePreventionAlert => vec![EventType::AltGateChargebackReceived],
            Self::SubscriptionUpdates => vec![EventType::SubscriptionUpdated],
            Self::SubscriptionUpdatesV2 => vec![EventType::SubscriptionUpdatedV2],
            Self::ReceivedCalculatedTax => vec![EventType::TaxerTaxCalculated],
        }
    }
}

/// Endpoint status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EndpointStatus {
    Active,
    Inactive,
}

/// Create webhook endpoint request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWebhookEndpointRequest {
    pub url: String,
    pub event_types: Vec<EventType>,
    pub status: EndpointStatus,
}

/// Update webhook endpoint request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateWebhookEndpointRequest {
    pub event_types: Vec<EventType>,
    pub status: EndpointStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Webhook endpoint response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookEndpointResponse {
    pub id: Uuid,
    pub url: String,
    pub event_types: Vec<EventType>,
    pub status: EndpointStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// List webhook endpoints response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListWebhookEndpointsResponse {
    pub data: Vec<WebhookEndpointResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<WebhookPagination>,
}

/// Webhook pagination
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookPagination {
    pub offset: i32,
    pub limit: i32,
    pub total_count: i32,
}

/// Network token tokenization type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkTokenTokenizationType {
    Vts,
    Mdes,
    Scof,
}

/// Network token status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum NetworkTokenStatus {
    Inactive,
    Active,
    Suspended,
    Deactivated,
    Deleted,
}

/// Network token webhook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTokenWebhook {
    pub card_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokenization_type: Option<NetworkTokenTokenizationType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<NetworkTokenStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_type_serialization() {
        let event = EventType::CardGateOrderUpdated;
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(json, r#""card_gate.order.updated""#);
    }

    #[test]
    fn test_event_type_subscription_v2() {
        let event = EventType::SubscriptionUpdatedV2;
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(json, r#""subscription.updated.v2""#);
    }

    #[test]
    fn test_endpoint_status_serialization() {
        let status = EndpointStatus::Active;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#""active""#);
    }

    #[test]
    fn test_network_token_status_serialization() {
        let status = NetworkTokenStatus::Active;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, r#""ACTIVE""#);
    }

    #[test]
    fn test_endpoint_event_type_api_version() {
        assert_eq!(EndpointEventType::SubscriptionUpdatesV2.api_version(), 2);
        assert_eq!(EndpointEventType::UpdatedCardOrder.api_version(), 1);
    }
}
