//! Alternative Payments API client (PayPal, UPI, etc.)

use reqwest::Method;

use crate::entities::{
    AlternativeRecurringRequest, AlternativeRecurringResponse, CheckAlternativeOrderStatusRequest,
    CheckAlternativeOrderStatusResponse, InitPaymentApmResponse, InitPaymentPaypalRequest,
    InitPaymentUpiRequest, RefundAlternativeOrderRequest, RefundAlternativeOrderResponse,
};
use crate::error::Result;
use crate::request::SolidgateClient;

use super::base_urls::ALTERNATIVE_PAYMENTS;

/// Alternative Payments API client
#[derive(Debug, Clone)]
pub struct AlternativePaymentsApi {
    client: SolidgateClient,
}

impl AlternativePaymentsApi {
    /// Create a new Alternative Payments API client
    pub fn new(client: SolidgateClient) -> Self {
        Self { client }
    }

    /// Get the init payment API
    pub fn init_payment(&self) -> InitPaymentApi {
        InitPaymentApi {
            client: self.client.clone(),
        }
    }

    /// Process a recurring alternative payment
    pub async fn recurring(
        &self,
        request: AlternativeRecurringRequest,
    ) -> Result<AlternativeRecurringResponse> {
        self.client
            .request(
                Method::POST,
                ALTERNATIVE_PAYMENTS,
                "recurring",
                &request,
                false,
            )
            .await
    }

    /// Check order status
    pub async fn check_order_status(
        &self,
        order_id: &str,
    ) -> Result<CheckAlternativeOrderStatusResponse> {
        let request = CheckAlternativeOrderStatusRequest {
            order_id: order_id.to_string(),
        };

        self.client
            .request(Method::POST, ALTERNATIVE_PAYMENTS, "status", &request, true)
            .await
    }

    /// Refund an order
    pub async fn refund_order(
        &self,
        request: RefundAlternativeOrderRequest,
    ) -> Result<RefundAlternativeOrderResponse> {
        self.client
            .request(
                Method::POST,
                ALTERNATIVE_PAYMENTS,
                "refund",
                &request,
                false,
            )
            .await
    }
}

/// Init Payment API for alternative payment methods
#[derive(Debug, Clone)]
pub struct InitPaymentApi {
    client: SolidgateClient,
}

impl InitPaymentApi {
    /// Initialize a PayPal payment
    pub async fn paypal(
        &self,
        request: InitPaymentPaypalRequest,
    ) -> Result<InitPaymentApmResponse> {
        self.client
            .request(
                Method::POST,
                ALTERNATIVE_PAYMENTS,
                "init-payment",
                &request,
                false,
            )
            .await
    }

    /// Initialize a UPI payment
    pub async fn upi(&self, request: InitPaymentUpiRequest) -> Result<InitPaymentApmResponse> {
        self.client
            .request(
                Method::POST,
                ALTERNATIVE_PAYMENTS,
                "init-payment",
                &request,
                true,
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alternative_payments_api_creation() {
        let client = SolidgateClient::new("merchant_id", "private_key_at_least_32_bytes!!");
        let api = AlternativePaymentsApi::new(client);
        assert!(format!("{:?}", api).contains("AlternativePaymentsApi"));
    }

    #[test]
    fn test_init_payment_api() {
        let client = SolidgateClient::new("merchant_id", "private_key_at_least_32_bytes!!");
        let api = AlternativePaymentsApi::new(client);
        let init_payment = api.init_payment();
        assert!(format!("{:?}", init_payment).contains("InitPaymentApi"));
    }
}
