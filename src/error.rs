//! Error types for the Solidgate SDK

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Result type alias for Solidgate SDK operations
pub type Result<T> = std::result::Result<T, SolidgateError>;

/// Main error type for Solidgate SDK
#[derive(Debug, thiserror::Error)]
pub enum SolidgateError {
    /// HTTP request failed
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    /// Solidgate API returned an error response
    #[error("Solidgate API error: {0:?}")]
    ApiError(ApiErrorResponse),

    /// Signature generation failed
    #[error("Signature generation failed: {0}")]
    SignatureError(String),

    /// Encryption failed
    #[error("Encryption failed: {0}")]
    EncryptionError(String),

    /// Serialization/deserialization failed
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    /// Rate limit exceeded
    #[error("Rate limit exceeded after {0} retries")]
    RateLimitExceeded(usize),

    /// Request timeout
    #[error("Request timeout")]
    Timeout,

    /// Generic error
    #[error("{0}")]
    Other(String),
}

/// Solidgate API error response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorResponse {
    pub error: HashMap<String, serde_json::Value>,
}

impl ApiErrorResponse {
    /// Check if the response body contains an error
    pub fn from_bytes(body: &[u8]) -> Result<Option<Self>> {
        // Empty body is not an error (some endpoints return empty 200 responses)
        if body.is_empty() {
            return Ok(None);
        }

        match serde_json::from_slice::<ApiErrorResponse>(body) {
            Ok(err_resp) => {
                if err_resp.error.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(err_resp))
                }
            }
            Err(_) => Ok(None), // Not an error response
        }
    }
}

impl std::fmt::Display for ApiErrorResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_error_from_empty_body() {
        let result = ApiErrorResponse::from_bytes(b"").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_api_error_from_valid_error() {
        let json = r#"{"error": {"code": "invalid_request", "message": "Invalid parameter"}}"#;
        let result = ApiErrorResponse::from_bytes(json.as_bytes()).unwrap();
        assert!(result.is_some());
        let err = result.unwrap();
        assert!(!err.error.is_empty());
    }

    #[test]
    fn test_api_error_from_empty_error_object() {
        let json = r#"{"error": {}}"#;
        let result = ApiErrorResponse::from_bytes(json.as_bytes()).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_api_error_from_non_error_response() {
        let json = r#"{"status": "ok", "data": {}}"#;
        let result = ApiErrorResponse::from_bytes(json.as_bytes()).unwrap();
        assert!(result.is_none());
    }
}
