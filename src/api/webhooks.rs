//! Webhooks API client

use reqwest::Method;
use uuid::Uuid;

use crate::entities::{
    CreateWebhookEndpointRequest, EndpointStatus, EventType, ListWebhookEndpointsResponse,
    UpdateWebhookEndpointRequest, WebhookEndpointResponse,
};
use crate::error::Result;
use crate::request::SolidgateClient;

use super::base_urls::WEBHOOKS;

/// Webhooks API client
#[derive(Debug, Clone)]
pub struct WebhooksApi {
    client: SolidgateClient,
}

impl WebhooksApi {
    /// Create a new Webhooks API client
    pub fn new(client: SolidgateClient) -> Self {
        Self { client }
    }

    /// Create a webhook endpoint
    pub async fn create_webhook_endpoint(
        &self,
        url: String,
        event_types: Vec<EventType>,
        status: EndpointStatus,
    ) -> Result<WebhookEndpointResponse> {
        let request = CreateWebhookEndpointRequest {
            url,
            event_types,
            status,
        };

        self.client
            .request(
                Method::POST,
                WEBHOOKS,
                "webhooks/endpoints",
                &request,
                false,
            )
            .await
    }

    /// List webhook endpoints
    pub async fn list_webhook_endpoints(
        &self,
        endpoint_ids: Option<Vec<Uuid>>,
        pagination_limit: Option<i32>,
        pagination_offset: Option<i32>,
    ) -> Result<ListWebhookEndpointsResponse> {
        // Build query parameters
        let mut query_params = Vec::new();

        if let Some(ids) = endpoint_ids {
            if !ids.is_empty() {
                let ids_str: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
                query_params.push(format!("filter[id]={}", ids_str.join(",")));
            }
        }

        if let Some(limit) = pagination_limit {
            if limit > 0 {
                query_params.push(format!("pagination[limit]={}", limit));
            }
        }

        if let Some(offset) = pagination_offset {
            if offset > 0 {
                query_params.push(format!("pagination[offset]={}", offset));
            }
        }

        let uri = if query_params.is_empty() {
            "webhooks/endpoints".to_string()
        } else {
            format!("webhooks/endpoints?{}", query_params.join("&"))
        };

        // Empty request for GET
        #[derive(serde::Serialize)]
        struct EmptyRequest {}

        self.client
            .request(Method::GET, WEBHOOKS, &uri, &EmptyRequest {}, false)
            .await
    }

    /// Update a webhook endpoint
    pub async fn update_webhook_endpoint(
        &self,
        id: Uuid,
        event_types: Vec<EventType>,
        name: Option<String>,
        status: EndpointStatus,
    ) -> Result<WebhookEndpointResponse> {
        let request = UpdateWebhookEndpointRequest {
            event_types,
            status,
            name,
        };

        let uri = format!("webhooks/endpoints/{}", id);

        self.client
            .request(Method::PATCH, WEBHOOKS, &uri, &request, false)
            .await
    }

    /// Delete a webhook endpoint
    pub async fn delete_webhook_endpoint(&self, id: Uuid) -> Result<()> {
        let uri = format!("webhooks/endpoints/{}", id);

        // Empty request for DELETE
        #[derive(serde::Serialize)]
        struct EmptyRequest {}

        self.client
            .request_no_response(Method::DELETE, WEBHOOKS, &uri, &EmptyRequest {}, false)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webhooks_api_creation() {
        let client = SolidgateClient::new("merchant_id", "private_key_at_least_32_bytes!!");
        let api = WebhooksApi::new(client);
        assert!(format!("{:?}", api).contains("WebhooksApi"));
    }
}
