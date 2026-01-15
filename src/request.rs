//! HTTP request handling for Solidgate API

use std::time::Duration;

use reqwest::{Client, Method, StatusCode};
use serde::{de::DeserializeOwned, Serialize};

use crate::{
    error::{ApiErrorResponse, Result, SolidgateError},
    signature::generate_signature,
};

/// HTTP headers used in Solidgate API requests
const SIGNATURE_HEADER: &str = "Signature";
const MERCHANT_HEADER: &str = "Merchant";
const CONTENT_TYPE_HEADER: &str = "Content-Type";
const ACCEPT_HEADER: &str = "Accept";
const APPLICATION_JSON: &str = "application/json";

/// Retry configuration
const MAX_RETRIES: usize = 2;
const RETRY_COOLDOWN: Duration = Duration::from_secs(5);
const MAX_RATE_LIMIT_RETRIES: usize = 5;
const BASE_BACKOFF_SECONDS: u64 = 2;

/// HTTP client for Solidgate API
#[derive(Debug, Clone)]
pub struct SolidgateClient {
    client: Client,
    merchant_id: String,
    private_key: String,
}

impl SolidgateClient {
    /// Create a new Solidgate HTTP client
    pub fn new(merchant_id: impl Into<String>, private_key: impl Into<String>) -> Self {
        Self {
            client: Client::new(),
            merchant_id: merchant_id.into(),
            private_key: private_key.into(),
        }
    }

    /// Make a request to the Solidgate API
    pub async fn request<Req, Resp>(
        &self,
        method: Method,
        base_url: &str,
        path: &str,
        request: &Req,
        skip_error_check: bool,
    ) -> Result<Resp>
    where
        Req: Serialize,
        Resp: DeserializeOwned,
    {
        let url = format!("{}{}", base_url, path);
        let request_bytes = if method != Method::GET {
            serde_json::to_vec(request)?
        } else {
            Vec::new()
        };

        let signature = generate_signature(&self.merchant_id, &self.private_key, &request_bytes);

        let mut retry_attempt = 0;

        loop {
            let result = self
                .execute_request(&method, &url, &request_bytes, &signature)
                .await;

            match result {
                Ok(body) => {
                    // Check for API error in response
                    if !skip_error_check {
                        if let Some(api_error) = ApiErrorResponse::from_bytes(&body)? {
                            return Err(SolidgateError::ApiError(api_error));
                        }
                    }

                    // Deserialize response
                    let response: Resp = serde_json::from_slice(&body)?;
                    return Ok(response);
                }
                Err(e) => {
                    if !e.is_retriable() || retry_attempt >= MAX_RETRIES {
                        return Err(e);
                    }
                    retry_attempt += 1;
                    tokio::time::sleep(RETRY_COOLDOWN).await;
                }
            }
        }
    }

    /// Make a request without expecting a response body
    pub async fn request_no_response<Req>(
        &self,
        method: Method,
        base_url: &str,
        path: &str,
        request: &Req,
        skip_error_check: bool,
    ) -> Result<()>
    where
        Req: Serialize,
    {
        let url = format!("{}{}", base_url, path);
        let request_bytes = if method != Method::GET {
            serde_json::to_vec(request)?
        } else {
            Vec::new()
        };

        let signature = generate_signature(&self.merchant_id, &self.private_key, &request_bytes);

        let mut retry_attempt = 0;

        loop {
            let result = self
                .execute_request(&method, &url, &request_bytes, &signature)
                .await;

            match result {
                Ok(body) => {
                    if !skip_error_check {
                        if let Some(api_error) = ApiErrorResponse::from_bytes(&body)? {
                            return Err(SolidgateError::ApiError(api_error));
                        }
                    }
                    return Ok(());
                }
                Err(e) => {
                    if !e.is_retriable() || retry_attempt >= MAX_RETRIES {
                        return Err(e);
                    }
                    retry_attempt += 1;
                    tokio::time::sleep(RETRY_COOLDOWN).await;
                }
            }
        }
    }

    /// Execute a single HTTP request with rate limit handling
    async fn execute_request(
        &self,
        method: &Method,
        url: &str,
        body: &[u8],
        signature: &str,
    ) -> Result<Vec<u8>> {
        let mut rate_limit_retries = 0;

        loop {
            let mut request_builder = self
                .client
                .request(method.clone(), url)
                .header(SIGNATURE_HEADER, signature)
                .header(MERCHANT_HEADER, &self.merchant_id)
                .header(CONTENT_TYPE_HEADER, APPLICATION_JSON)
                .header(ACCEPT_HEADER, APPLICATION_JSON);

            if method != Method::GET && !body.is_empty() {
                request_builder = request_builder.body(body.to_vec());
            }

            let response = request_builder.send().await?;
            let status = response.status();

            // Handle rate limiting (429)
            if status == StatusCode::TOO_MANY_REQUESTS {
                rate_limit_retries += 1;

                if rate_limit_retries > MAX_RATE_LIMIT_RETRIES {
                    return Err(SolidgateError::RateLimitExceeded(MAX_RATE_LIMIT_RETRIES));
                }

                let backoff =
                    calculate_backoff(rate_limit_retries, response.headers().get("Retry-After"));
                tokio::time::sleep(backoff).await;
                continue;
            }

            let body = response.bytes().await?.to_vec();

            // Check for HTTP errors
            if !status.is_success() {
                let is_retriable =
                    status.is_server_error() || status == StatusCode::REQUEST_TIMEOUT;

                if is_retriable {
                    return Err(SolidgateError::Other(format!(
                        "HTTP error {}: {}",
                        status,
                        String::from_utf8_lossy(&body)
                    )));
                } else {
                    // Non-retriable client error - try to parse as API error
                    if let Some(api_error) = ApiErrorResponse::from_bytes(&body)? {
                        return Err(SolidgateError::ApiError(api_error));
                    }
                    return Err(SolidgateError::Other(format!(
                        "HTTP error {}: {}",
                        status,
                        String::from_utf8_lossy(&body)
                    )));
                }
            }

            return Ok(body);
        }
    }
}

/// Calculate backoff duration for rate limiting
fn calculate_backoff(
    retry_count: usize,
    retry_after_header: Option<&reqwest::header::HeaderValue>,
) -> Duration {
    // Try to use Retry-After header first
    if let Some(header) = retry_after_header {
        if let Ok(header_str) = header.to_str() {
            if let Ok(seconds) = header_str.parse::<u64>() {
                if seconds > 0 {
                    return Duration::from_secs(seconds);
                }
            }
        }
    }

    // Exponential backoff with jitter
    let backoff_secs = BASE_BACKOFF_SECONDS << retry_count;
    let jitter_ms = rand::random::<u64>() % 1000;
    Duration::from_secs(backoff_secs) + Duration::from_millis(jitter_ms)
}

impl SolidgateError {
    /// Check if the error is retriable
    fn is_retriable(&self) -> bool {
        matches!(self, SolidgateError::HttpError(_) | SolidgateError::Timeout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_backoff_with_header() {
        let header = reqwest::header::HeaderValue::from_static("5");
        let backoff = calculate_backoff(1, Some(&header));
        assert_eq!(backoff, Duration::from_secs(5));
    }

    #[test]
    fn test_calculate_backoff_without_header() {
        let backoff = calculate_backoff(0, None);
        // Should be BASE_BACKOFF_SECONDS (2) + some jitter
        assert!(backoff >= Duration::from_secs(2));
        assert!(backoff < Duration::from_secs(3));
    }

    #[test]
    fn test_calculate_backoff_exponential() {
        let backoff1 = calculate_backoff(1, None);
        let backoff2 = calculate_backoff(2, None);

        // backoff1 should be around 4 seconds (2 << 1)
        assert!(backoff1 >= Duration::from_secs(4));
        assert!(backoff1 < Duration::from_secs(5));

        // backoff2 should be around 8 seconds (2 << 2)
        assert!(backoff2 >= Duration::from_secs(8));
        assert!(backoff2 < Duration::from_secs(9));
    }
}
