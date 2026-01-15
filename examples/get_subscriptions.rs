//! Example: Fetch subscriptions for a customer
//!
//! Usage:
//!   SOLIDGATE_MERCHANT_ID=your_merchant_id \
//!   SOLIDGATE_PRIVATE_KEY=your_private_key \
//!   cargo run --example get_subscriptions -- <customer_id>
//!
//! Or to check subscription status:
//!   cargo run --example get_subscriptions -- --status <subscription_id>

use std::env;
use uuid::Uuid;

use solidgate_mcp::SolidgateSDK;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Get credentials from environment
    let merchant_id = env::var("SOLIDGATE_MERCHANT_ID")
        .expect("SOLIDGATE_MERCHANT_ID environment variable required");
    let private_key = env::var("SOLIDGATE_PRIVATE_KEY")
        .expect("SOLIDGATE_PRIVATE_KEY environment variable required");

    // Parse command line arguments
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("  {} <customer_id>              - List subscriptions for customer", args[0]);
        eprintln!("  {} --status <subscription_id> - Get subscription status", args[0]);
        std::process::exit(1);
    }

    // Create SDK client
    let sdk = SolidgateSDK::new(&merchant_id, &private_key);
    let subscriptions_api = sdk.subscriptions();

    if args.len() >= 3 && args[1] == "--status" {
        // Get subscription status
        let subscription_id = Uuid::parse_str(&args[2])
            .expect("Invalid subscription UUID");
        
        println!("Fetching status for subscription: {}", subscription_id);
        
        match subscriptions_api.subscription_status(subscription_id).await {
            Ok(response) => {
                println!("\n✅ Subscription Status:");
                println!("{}", serde_json::to_string_pretty(&response)?);
            }
            Err(e) => {
                eprintln!("\n❌ Error fetching subscription status: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        // List subscriptions for customer
        let customer_id = Uuid::parse_str(&args[1])
            .expect("Invalid customer UUID");
        
        println!("Fetching subscriptions for customer: {}", customer_id);
        
        match subscriptions_api.retrieve_subscriptions_by_customer_id(customer_id).await {
            Ok(subscriptions) => {
                if subscriptions.is_empty() {
                    println!("\n📭 No subscriptions found for this customer.");
                } else {
                    println!("\n✅ Found {} subscription(s):", subscriptions.len());
                    for (id, subscription) in &subscriptions {
                        println!("\n--- Subscription {} ---", id);
                        println!("{}", serde_json::to_string_pretty(&subscription)?);
                    }
                }
            }
            Err(e) => {
                eprintln!("\n❌ Error fetching subscriptions: {}", e);
                std::process::exit(1);
            }
        }
    }

    Ok(())
}
