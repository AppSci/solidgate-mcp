//! Subscriptions API client

use reqwest::Method;
use std::collections::HashMap;
use uuid::Uuid;

use crate::entities::{
    CancelSubscriptionCode, CancelSubscriptionRequest, CancelSubscriptionResponse,
    InvoiceOrdersRequest, InvoiceOrdersResponse, PausePoint, PauseSubscriptionRequest,
    PauseSubscriptionResponse, RemovePauseResponse, RestoreSubscriptionRequest,
    RestoreSubscriptionResponse, SolidTime, Subscription, SubscriptionInvoicesRequest,
    SubscriptionInvoicesResponse, SubscriptionListByCustomerRequest, SubscriptionStatusRequest,
    SubscriptionStatusResponse, SubscriptionUpdateTokenRequest, SwitchSubscriptionRequest,
    SwitchSubscriptionResponse, UpdateSubscriptionRequest, UpdateSubscriptionResponse,
};
use crate::error::Result;
use crate::request::SolidgateClient;

use super::base_urls::SUBSCRIPTIONS;

/// Subscriptions API client
#[derive(Debug, Clone)]
pub struct SubscriptionsApi {
    client: SolidgateClient,
}

impl SubscriptionsApi {
    /// Create a new Subscriptions API client
    pub fn new(client: SolidgateClient) -> Self {
        Self { client }
    }

    /// Switch a subscription to a different product
    pub async fn switch_subscription(
        &self,
        subscription_id: Uuid,
        new_product_id: Uuid,
    ) -> Result<SwitchSubscriptionResponse> {
        let request = SwitchSubscriptionRequest {
            subscription_id,
            new_product_id,
        };

        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/switch-subscription-product",
                &request,
                false,
            )
            .await
    }

    /// Retrieve subscriptions by customer ID
    pub async fn retrieve_subscriptions_by_customer_id(
        &self,
        customer_id: Uuid,
    ) -> Result<HashMap<String, Subscription>> {
        let request = SubscriptionListByCustomerRequest {
            customer_account_id: customer_id.to_string(),
        };

        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/list",
                &request,
                false,
            )
            .await
    }

    /// Update subscription token
    pub async fn update_subscription_token(
        &self,
        subscription_id: Uuid,
        token: String,
    ) -> Result<()> {
        let request = SubscriptionUpdateTokenRequest {
            subscription_id,
            token,
        };

        self.client
            .request_no_response(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/update-token",
                &request,
                false,
            )
            .await
    }

    /// Get subscription status
    pub async fn subscription_status(
        &self,
        subscription_id: Uuid,
    ) -> Result<SubscriptionStatusResponse> {
        let request = SubscriptionStatusRequest { subscription_id };

        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/status",
                &request,
                false,
            )
            .await
    }

    /// Get subscription invoices
    pub async fn subscription_invoices(
        &self,
        subscription_id: Uuid,
    ) -> Result<SubscriptionInvoicesResponse> {
        let request = SubscriptionInvoicesRequest { subscription_id };

        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/invoice/list",
                &request,
                false,
            )
            .await
    }

    /// Get invoice orders
    pub async fn invoice_orders(&self, invoice_id: Uuid) -> Result<InvoiceOrdersResponse> {
        let request = InvoiceOrdersRequest { invoice_id };

        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/order/list",
                &request,
                false,
            )
            .await
    }

    /// Cancel a subscription
    pub async fn cancel_subscription(
        &self,
        subscription_id: Uuid,
        force: bool,
        cancel_code: CancelSubscriptionCode,
    ) -> Result<CancelSubscriptionResponse> {
        let request = CancelSubscriptionRequest {
            subscription_id,
            force,
            cancel_code,
        };

        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/cancel",
                &request,
                false,
            )
            .await
    }

    /// Pause a subscription
    pub async fn pause_subscription(
        &self,
        subscription_id: Uuid,
        from: SolidTime,
        to: SolidTime,
    ) -> Result<PauseSubscriptionResponse> {
        let request = PauseSubscriptionRequest {
            start_point: PausePoint {
                r#type: "constant".to_string(),
                date: from,
            },
            stop_point: PausePoint {
                r#type: "constant".to_string(),
                date: to,
            },
        };

        let uri = format!("subscriptions/{}/pause-schedule", subscription_id);

        self.client
            .request(Method::POST, SUBSCRIPTIONS, &uri, &request, false)
            .await
    }

    /// Remove pause from a subscription
    pub async fn remove_pause(&self, subscription_id: Uuid) -> Result<RemovePauseResponse> {
        let uri = format!("subscriptions/{}/pause-schedule", subscription_id);

        // Empty request body for DELETE
        #[derive(serde::Serialize)]
        struct EmptyRequest {}

        self.client
            .request(Method::DELETE, SUBSCRIPTIONS, &uri, &EmptyRequest {}, false)
            .await
    }

    /// Restore a cancelled subscription
    pub async fn restore_subscription(
        &self,
        subscription_id: Uuid,
        desired_expired_at: Option<SolidTime>,
    ) -> Result<RestoreSubscriptionResponse> {
        let request = RestoreSubscriptionRequest {
            subscription_id,
            expired_at: desired_expired_at,
        };

        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/restore",
                &request,
                false,
            )
            .await
    }

    /// Update a subscription
    pub async fn update_subscription(
        &self,
        request: UpdateSubscriptionRequest,
    ) -> Result<UpdateSubscriptionResponse> {
        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "subscription/update",
                &request,
                false,
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subscriptions_api_creation() {
        let client = SolidgateClient::new("merchant_id", "private_key_at_least_32_bytes!!");
        let api = SubscriptionsApi::new(client);
        // Just verify it compiles and creates without panic
        assert!(format!("{:?}", api).contains("SubscriptionsApi"));
    }
}
