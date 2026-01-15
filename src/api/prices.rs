//! Products and Prices API client

use reqwest::Method;
use uuid::Uuid;

use crate::entities::{
    CalculatePriceRequest, CalculatePriceResponse, GetPricesRequest, GetPricesResponse,
};
use crate::error::Result;
use crate::request::SolidgateClient;

use super::base_urls::SUBSCRIPTIONS;

/// Products and Prices API client
#[derive(Debug, Clone)]
pub struct PricesApi {
    client: SolidgateClient,
}

impl PricesApi {
    /// Create a new Prices API client
    pub fn new(client: SolidgateClient) -> Self {
        Self { client }
    }

    /// Check if a product exists
    pub async fn product_exists(&self, product_id: Uuid) -> Result<bool> {
        let uri = format!("products/{}", product_id);

        // Empty request for GET
        #[derive(serde::Serialize)]
        struct EmptyRequest {}

        // Try to get the product - if it returns 404, the product doesn't exist
        match self
            .client
            .request::<EmptyRequest, serde_json::Value>(
                Method::GET,
                SUBSCRIPTIONS,
                &uri,
                &EmptyRequest {},
                true,
            )
            .await
        {
            Ok(_) => Ok(true),
            Err(crate::error::SolidgateError::ApiError(ref e)) => {
                // Check if error contains a 404 code
                if let Some(code) = e.error.get("code") {
                    if code.as_str() == Some("404") || code.to_string().contains("404") {
                        return Ok(false);
                    }
                }
                Err(crate::error::SolidgateError::ApiError(e.clone()))
            }
            Err(e) => Err(e),
        }
    }

    /// Get product prices
    pub async fn get_product_prices(&self, request: GetPricesRequest) -> Result<GetPricesResponse> {
        let uri = format!("products/{}/prices", request.product_id);

        self.client
            .request(Method::GET, SUBSCRIPTIONS, &uri, &request, false)
            .await
    }

    /// Calculate price for a product
    pub async fn calculate_price(
        &self,
        request: CalculatePriceRequest,
    ) -> Result<CalculatePriceResponse> {
        self.client
            .request(
                Method::POST,
                SUBSCRIPTIONS,
                "products/calculatePrice",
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
    fn test_prices_api_creation() {
        let client = SolidgateClient::new("merchant_id", "private_key_at_least_32_bytes!!");
        let api = PricesApi::new(client);
        assert!(format!("{:?}", api).contains("PricesApi"));
    }
}
