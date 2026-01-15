//! Solidgate MCP Server
//!
//! An MCP server that exposes Solidgate payment gateway operations as tools.
//!
//! ## Usage
//!
//! Run the server with stdio transport:
//! ```bash
//! solidgate-mcp
//! ```
//!
//! Or with pre-configured credentials:
//! ```bash
//! SOLIDGATE_MERCHANT_ID=your_merchant_id \
//! SOLIDGATE_PRIVATE_KEY=your_private_key \
//! solidgate-mcp
//! ```
//!
//! ## Claude Desktop Configuration
//!
//! Add to your `claude_desktop_config.json`:
//! ```json
//! {
//!   "mcpServers": {
//!     "solidgate": {
//!       "command": "/path/to/solidgate-mcp",
//!       "args": [],
//!       "env": {
//!         "SOLIDGATE_MERCHANT_ID": "your_merchant_id",
//!         "SOLIDGATE_PRIVATE_KEY": "your_private_key"
//!       }
//!     }
//!   }
//! }
//! ```

use std::env;

use rmcp::{transport::stdio, ServiceExt};
use solidgate_mcp::mcp::SolidgateMcpServer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging to stderr (stdout is used for MCP communication)
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "solidgate_mcp=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .init();

    tracing::info!("Starting Solidgate MCP Server v{}", env!("CARGO_PKG_VERSION"));

    // Create server - optionally with pre-configured credentials from environment
    let server = match (
        env::var("SOLIDGATE_MERCHANT_ID"),
        env::var("SOLIDGATE_PRIVATE_KEY"),
    ) {
        (Ok(merchant_id), Ok(private_key)) => {
            tracing::info!("Using credentials from environment variables");
            SolidgateMcpServer::with_credentials(&merchant_id, &private_key)
        }
        _ => {
            tracing::info!("No credentials in environment, use configure_credentials tool");
            SolidgateMcpServer::new()
        }
    };

    // Start the server with stdio transport
    let service = server.serve(stdio()).await?;
    
    tracing::info!("Server started, waiting for requests...");
    
    // Wait for the service to complete
    service.waiting().await?;

    tracing::info!("Server shutting down");
    Ok(())
}
