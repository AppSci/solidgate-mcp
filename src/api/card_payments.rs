//! Card Payments API client

use reqwest::Method;

use crate::entities::{
    CardRecurringRequest, CardRecurringResponse, CheckCardOrderStatusResponse,
    CheckOrderStatusRequest, RefundCardOrderRequest, RefundCardOrderResponse, VoidCardOrderRequest,
    VoidOrderResponse,
};
use crate::error::Result;
use crate::request::SolidgateClient;

use super::base_urls::CARD_PAYMENTS;

/// Card Payments API client
#[derive(Debug, Clone)]
pub struct CardPaymentsApi {
    client: SolidgateClient,
}

impl CardPaymentsApi {
    /// Create a new Card Payments API client
    pub fn new(client: SolidgateClient) -> Self {
        Self { client }
    }

    /// Process a recurring card payment
    pub async fn recurring(&self, request: CardRecurringRequest) -> Result<CardRecurringResponse> {
        self.client
            .request(Method::POST, CARD_PAYMENTS, "recurring", &request, false)
            .await
    }

    /// Check order status
    pub async fn check_order_status(&self, order_id: &str) -> Result<CheckCardOrderStatusResponse> {
        let request = CheckOrderStatusRequest {
            order_id: order_id.to_string(),
        };

        self.client
            .request(Method::POST, CARD_PAYMENTS, "status", &request, true)
            .await
    }

    /// Refund an order
    pub async fn refund_order(
        &self,
        request: RefundCardOrderRequest,
    ) -> Result<RefundCardOrderResponse> {
        self.client
            .request(Method::POST, CARD_PAYMENTS, "refund", &request, false)
            .await
    }

    /// Void an order
    pub async fn void_order(&self, request: VoidCardOrderRequest) -> Result<VoidOrderResponse> {
        self.client
            .request(Method::POST, CARD_PAYMENTS, "void", &request, false)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_card_payments_api_creation() {
        let client = SolidgateClient::new("merchant_id", "private_key_at_least_32_bytes!!");
        let api = CardPaymentsApi::new(client);
        assert!(format!("{:?}", api).contains("CardPaymentsApi"));
    }
}
