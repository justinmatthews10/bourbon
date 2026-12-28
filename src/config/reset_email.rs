use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct ResetEmail {
    /// How long everyone waits after asking for a reset link, so the email leaves while the processor still runs.
    /// Only the hosted copies need it (`bin/deploy`).
    #[env("RESET_EMAIL_WAIT_MS")]
    pub wait_ms: Option<i64>,
}
