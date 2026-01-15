//! MCP Tools for Solidgate operations

use std::sync::Arc;

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler,
};
use serde::Deserialize;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    entities::{CancelSubscriptionCode, RefundCardOrderRequest, SolidTime},
    SolidgateSDK,
};

/// MCP Server for Solidgate payment operations
#[derive(Clone)]
pub struct SolidgateMcpServer {
    sdk: Arc<RwLock<Option<SolidgateSDK>>>,
    tool_router: ToolRouter<Self>,
}

// ============================================================================
// Tool Parameter Types
// ============================================================================

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ConfigureCredentialsParams {
    /// Solidgate merchant ID (API public key)
    pub merchant_id: String,
    /// Solidgate private key (API secret key)
    pub private_key: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetSubscriptionsParams {
    /// Customer account ID (UUID)
    pub customer_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetSubscriptionStatusParams {
    /// Subscription ID (UUID)
    pub subscription_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CancelSubscriptionParams {
    /// Subscription ID (UUID)
    pub subscription_id: String,
    /// Force immediate cancellation (true) or cancel at end of billing period (false)
    #[serde(default)]
    pub force: bool,
    /// Cancellation reason code: "8.14" (CustomerRequest), "8.11" (TokenRevokedByCustomer), "8.10" (TokenHasExpired), "8.09" (FailedRedemption), "8.06" (SupportRequest), "0.00" (BackendRequest)
    #[serde(default = "default_cancel_code")]
    pub cancel_code: String,
}

fn default_cancel_code() -> String {
    "8.14".to_string()
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PauseSubscriptionParams {
    /// Subscription ID (UUID)
    pub subscription_id: String,
    /// Pause start date (Unix timestamp in seconds)
    pub from_timestamp: i64,
    /// Pause end date (Unix timestamp in seconds)
    pub to_timestamp: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RestoreSubscriptionParams {
    /// Subscription ID (UUID)
    pub subscription_id: String,
    /// Optional new expiration date (Unix timestamp in seconds)
    #[serde(default)]
    pub expired_at_timestamp: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CheckOrderStatusParams {
    /// Order ID
    pub order_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RefundOrderParams {
    /// Order ID (UUID)
    pub order_id: String,
    /// Amount to refund in minor currency units (cents)
    pub amount: i64,
}

// ============================================================================
// Tool Router Implementation
// ============================================================================

#[tool_router]
impl SolidgateMcpServer {
    /// Create a new Solidgate MCP server
    pub fn new() -> Self {
        Self {
            sdk: Arc::new(RwLock::new(None)),
            tool_router: Self::tool_router(),
        }
    }

    /// Create a new Solidgate MCP server with pre-configured credentials
    pub fn with_credentials(merchant_id: &str, private_key: &str) -> Self {
        Self {
            sdk: Arc::new(RwLock::new(Some(SolidgateSDK::new(
                merchant_id,
                private_key,
            )))),
            tool_router: Self::tool_router(),
        }
    }

    /// Get the SDK, returning an error if not configured
    async fn get_sdk(&self) -> Result<SolidgateSDK, McpError> {
        self.sdk.read().await.clone().ok_or_else(|| {
            McpError::invalid_request(
                "SDK not configured. Call configure_credentials first.",
                None,
            )
        })
    }

    #[tool(description = "Configure Solidgate API credentials. Must be called before using other tools if credentials were not provided via environment variables.")]
    async fn configure_credentials(
        &self,
        Parameters(params): Parameters<ConfigureCredentialsParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = SolidgateSDK::new(&params.merchant_id, &params.private_key);
        *self.sdk.write().await = Some(sdk);

        Ok(CallToolResult::success(vec![Content::text(
            "Solidgate credentials configured successfully",
        )]))
    }

    #[tool(description = "List all subscriptions for a customer by their account ID")]
    async fn get_subscriptions(
        &self,
        Parameters(params): Parameters<GetSubscriptionsParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = self.get_sdk().await?;

        let customer_id = Uuid::parse_str(&params.customer_id).map_err(|e| {
            McpError::invalid_params(format!("Invalid customer_id UUID: {}", e), None)
        })?;

        match sdk
            .subscriptions()
            .retrieve_subscriptions_by_customer_id(customer_id)
            .await
        {
            Ok(subscriptions) => {
                let json = serde_json::to_string_pretty(&subscriptions).map_err(|e| {
                    McpError::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(CallToolResult::success(vec![Content::text(json)]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to get subscriptions: {}",
                e
            ))])),
        }
    }

    #[tool(
        description = "Get detailed status of a specific subscription including invoices and payment history"
    )]
    async fn get_subscription_status(
        &self,
        Parameters(params): Parameters<GetSubscriptionStatusParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = self.get_sdk().await?;

        let subscription_id = Uuid::parse_str(&params.subscription_id).map_err(|e| {
            McpError::invalid_params(format!("Invalid subscription_id UUID: {}", e), None)
        })?;

        match sdk.subscriptions().subscription_status(subscription_id).await {
            Ok(status) => {
                let json = serde_json::to_string_pretty(&status).map_err(|e| {
                    McpError::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(CallToolResult::success(vec![Content::text(json)]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to get subscription status: {}",
                e
            ))])),
        }
    }

    #[tool(
        description = "Cancel a subscription. Use force=true for immediate cancellation or force=false to cancel at end of billing period."
    )]
    async fn cancel_subscription(
        &self,
        Parameters(params): Parameters<CancelSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = self.get_sdk().await?;

        let subscription_id = Uuid::parse_str(&params.subscription_id).map_err(|e| {
            McpError::invalid_params(format!("Invalid subscription_id UUID: {}", e), None)
        })?;

        let cancel_code = match params.cancel_code.as_str() {
            "8.14" => CancelSubscriptionCode::CustomerRequest,
            "8.11" => CancelSubscriptionCode::TokenRevokedByCustomer,
            "8.10" => CancelSubscriptionCode::TokenHasExpired,
            "8.09" => CancelSubscriptionCode::FailedRedemption,
            "8.06" => CancelSubscriptionCode::SupportRequest,
            "0.00" => CancelSubscriptionCode::BackendRequest,
            _ => {
                return Err(McpError::invalid_params(
                    format!(
                        "Invalid cancel_code: {}. Valid codes: 8.14, 8.11, 8.10, 8.09, 8.06, 0.00",
                        params.cancel_code
                    ),
                    None,
                ))
            }
        };

        match sdk
            .subscriptions()
            .cancel_subscription(subscription_id, params.force, cancel_code)
            .await
        {
            Ok(response) => {
                let json = serde_json::to_string_pretty(&response).map_err(|e| {
                    McpError::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Subscription cancelled successfully: {}",
                    json
                ))]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to cancel subscription: {}",
                e
            ))])),
        }
    }

    #[tool(description = "Pause a subscription for a specified time period")]
    async fn pause_subscription(
        &self,
        Parameters(params): Parameters<PauseSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = self.get_sdk().await?;

        let subscription_id = Uuid::parse_str(&params.subscription_id).map_err(|e| {
            McpError::invalid_params(format!("Invalid subscription_id UUID: {}", e), None)
        })?;

        let from = SolidTime::from_timestamp(params.from_timestamp)
            .ok_or_else(|| McpError::invalid_params("Invalid from_timestamp", None))?;
        let to = SolidTime::from_timestamp(params.to_timestamp)
            .ok_or_else(|| McpError::invalid_params("Invalid to_timestamp", None))?;

        match sdk
            .subscriptions()
            .pause_subscription(subscription_id, from, to)
            .await
        {
            Ok(response) => {
                let json = serde_json::to_string_pretty(&response).map_err(|e| {
                    McpError::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Subscription paused successfully: {}",
                    json
                ))]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to pause subscription: {}",
                e
            ))])),
        }
    }

    #[tool(description = "Restore a previously cancelled subscription")]
    async fn restore_subscription(
        &self,
        Parameters(params): Parameters<RestoreSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = self.get_sdk().await?;

        let subscription_id = Uuid::parse_str(&params.subscription_id).map_err(|e| {
            McpError::invalid_params(format!("Invalid subscription_id UUID: {}", e), None)
        })?;

        let expired_at = params.expired_at_timestamp.and_then(SolidTime::from_timestamp);

        match sdk
            .subscriptions()
            .restore_subscription(subscription_id, expired_at)
            .await
        {
            Ok(response) => {
                let json = serde_json::to_string_pretty(&response).map_err(|e| {
                    McpError::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Subscription restored successfully: {}",
                    json
                ))]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to restore subscription: {}",
                e
            ))])),
        }
    }

    #[tool(description = "Check the status of a card payment order")]
    async fn check_order_status(
        &self,
        Parameters(params): Parameters<CheckOrderStatusParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = self.get_sdk().await?;

        match sdk.card_payments().check_order_status(&params.order_id).await {
            Ok(status) => {
                let json = serde_json::to_string_pretty(&status).map_err(|e| {
                    McpError::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(CallToolResult::success(vec![Content::text(json)]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to check order status: {}",
                e
            ))])),
        }
    }

    #[tool(description = "Refund a card payment order (full or partial refund)")]
    async fn refund_order(
        &self,
        Parameters(params): Parameters<RefundOrderParams>,
    ) -> Result<CallToolResult, McpError> {
        let sdk = self.get_sdk().await?;

        let order_id = Uuid::parse_str(&params.order_id)
            .map_err(|e| McpError::invalid_params(format!("Invalid order_id UUID: {}", e), None))?;

        let request = RefundCardOrderRequest {
            order_id,
            amount: params.amount,
        };

        match sdk.card_payments().refund_order(request).await {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(format!(
                "Order {} refunded successfully. Amount: {} (minor units)",
                order_id, params.amount
            ))])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!(
                "Failed to refund order: {}",
                e
            ))])),
        }
    }
}

impl Default for SolidgateMcpServer {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Server Handler Implementation
// ============================================================================

#[tool_handler]
impl ServerHandler for SolidgateMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "solidgate-mcp".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                ..Default::default()
            },
            instructions: Some(
                "Solidgate Payment Gateway MCP Server. \
                 \n\nAvailable tools:\
                 \n- configure_credentials: Set up API credentials (required first if not using env vars)\
                 \n- get_subscriptions: List subscriptions for a customer\
                 \n- get_subscription_status: Get detailed subscription status\
                 \n- cancel_subscription: Cancel a subscription\
                 \n- pause_subscription: Pause a subscription\
                 \n- restore_subscription: Restore a cancelled subscription\
                 \n- check_order_status: Check card payment order status\
                 \n- refund_order: Refund a card payment order\
                 \n\nNote: Set SOLIDGATE_MERCHANT_ID and SOLIDGATE_PRIVATE_KEY environment variables, or call configure_credentials tool first."
                    .into(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_creation() {
        let server = SolidgateMcpServer::new();
        let info = server.get_info();
        // from_build_env() uses CARGO_PKG_NAME which is "solidgate-mcp"
        assert!(
            info.server_info.name.contains("solidgate"),
            "Expected name to contain 'solidgate', got: {}",
            info.server_info.name
        );
    }

    #[test]
    fn test_server_with_credentials() {
        let server =
            SolidgateMcpServer::with_credentials("test_merchant", "test_key_32_bytes_long!!");
        let info = server.get_info();
        assert!(
            info.server_info.name.contains("solidgate"),
            "Expected name to contain 'solidgate', got: {}",
            info.server_info.name
        );
    }
}
