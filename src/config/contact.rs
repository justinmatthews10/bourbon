use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Contact {
    /// Where people can write to about the app. Everyone can read it on the privacy and terms pages.
    #[env("CONTACT_EMAIL")]
    pub email: Option<String>,
}
