use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Proxy {
    /// Set only where nothing but the hosting provider's proxy can reach the app, as on Cloud Run.
    /// Anywhere else, visitors could forge their address and dodge login throttling.
    #[env("TRUST_HOSTING_PROXY")]
    pub trust_hosting_proxy: Option<bool>,
}
