// Generated from apps/api/public/openapi.json by sdks/generator. Do not edit.

use super::resources::{AccountsResource, EventsResource, PortalsResource, ServicesResource, SessionsResource, UsageResource, WebhookDeliveriesResource, WebhookEndpointsResource};
use crate::client::ApiClient;

/// The one version of all eight SDKs (sdks/VERSION).
pub const VERSION: &str = "0.1.0";

/// Every call of the API, by resource. `Multifactor` adds what the SDK does by itself.
#[derive(Debug, Clone)]
pub struct Resources {
    pub services: ServicesResource,
    pub portals: PortalsResource,
    pub accounts: AccountsResource,
    pub sessions: SessionsResource,
    pub webhook_endpoints: WebhookEndpointsResource,
    pub webhook_deliveries: WebhookDeliveriesResource,
    pub events: EventsResource,
    pub usage: UsageResource,
}

impl Resources {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            services: ServicesResource::new(api.clone()),
            portals: PortalsResource::new(api.clone()),
            accounts: AccountsResource::new(api.clone()),
            sessions: SessionsResource::new(api.clone()),
            webhook_endpoints: WebhookEndpointsResource::new(api.clone()),
            webhook_deliveries: WebhookDeliveriesResource::new(api.clone()),
            events: EventsResource::new(api.clone()),
            usage: UsageResource::new(api.clone()),
        }
    }
}
