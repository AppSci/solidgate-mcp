//! Price and product-related entities

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Amount;

/// Get prices request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPricesRequest {
    pub product_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currencies: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

/// Get prices response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPricesResponse {
    pub data: Vec<PriceData>,
    pub pagination: Pagination,
}

/// Price data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceData {
    pub id: String,
    pub default: bool,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub product_price: Amount,
    pub trial_price: Amount,
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

/// Pagination info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub offset: i32,
    pub limit: i32,
    pub total_count: i32,
}

/// Calculate price request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculatePriceRequest {
    pub product_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<PriceLocation>,
}

/// Price location
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLocation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
}

/// Calculate price response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculatePriceResponse {
    pub product_id: Uuid,
    pub price_id: Uuid,
    pub currency: String,
    pub total_amount: Amount,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax: Option<PriceTaxCalculation>,
}

/// Price tax calculation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceTaxCalculation {
    pub tax_amount: Amount,
    pub taxable_amount: Amount,
    pub location: String,
    pub rate: f64,
    pub is_included: bool,
}

/// Product info (for checking if product exists)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination_serialization() {
        let pagination = Pagination {
            offset: 0,
            limit: 10,
            total_count: 100,
        };
        let json = serde_json::to_string(&pagination).unwrap();
        assert!(json.contains("\"offset\":0"));
        assert!(json.contains("\"limit\":10"));
        assert!(json.contains("\"total_count\":100"));
    }

    #[test]
    fn test_price_location_serialization() {
        let location = PriceLocation {
            country: Some("US".to_string()),
            ip_address: None,
        };
        let json = serde_json::to_string(&location).unwrap();
        assert!(json.contains("\"country\":\"US\""));
        assert!(!json.contains("ip_address"));
    }

    #[test]
    fn test_calculate_price_request() {
        let req = CalculatePriceRequest {
            product_id: Uuid::nil(),
            currency: Some("USD".to_string()),
            location: Some(PriceLocation {
                country: Some("US".to_string()),
                ip_address: None,
            }),
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"currency\":\"USD\""));
    }
}
