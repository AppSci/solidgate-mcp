//! API client modules for Solidgate services

pub mod alternative_payments;
pub mod card_payments;
pub mod prices;
pub mod subscriptions;
pub mod webhooks;

pub use alternative_payments::AlternativePaymentsApi;
pub use card_payments::CardPaymentsApi;
pub use prices::PricesApi;
pub use subscriptions::SubscriptionsApi;
pub use webhooks::WebhooksApi;

/// Base URLs for Solidgate APIs
pub mod base_urls {
    pub const SUBSCRIPTIONS: &str = "https://subscriptions.solidgate.com/api/v1/";
    pub const CARD_PAYMENTS: &str = "https://pay.solidgate.com/api/v1/";
    pub const ALTERNATIVE_PAYMENTS: &str = "https://gate.solidgate.com/api/v1/";
    pub const REPORTS: &str = "https://reports.solidgate.com/api/v1/";
    pub const WEBHOOKS: &str = "https://api.solidgate.com/api/v1/";
}
