use laravel::inertia::{self, Page, props};

use crate::config::contact::Contact;

pub async fn privacy() -> Page {
    inertia::render("Privacy", props! { contact => contact() })
}

pub async fn terms() -> Page {
    inertia::render("Terms", props! { contact => contact() })
}

fn contact() -> Option<String> {
    let email = laravel::config().section::<Contact>().email.clone();
    email.filter(|email| !email.is_empty())
}
