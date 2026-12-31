use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Proxy {
    /// Set only where nothing but the hosting provider's proxy can reach the app, as on Cloud Run.
    /// Anywhere else, visitors could forge their address and dodge login throttling.
    #[env("TRUST_HOSTING_PROXY")]
    pub trust_hosting_proxy: Option<bool>,
    /// The host name the hosting gave the app. It keeps working beside a domain of our own, and the deploy checks use it.
    #[env("HOSTING_HOST")]
    pub hosting_host: Option<String>,
    /// Shows that a request comes through our own address (`cloudflare/address`). Only the two sides know it.
    #[env("FRONT_KEY")]
    pub front_key: Option<String>,
}
