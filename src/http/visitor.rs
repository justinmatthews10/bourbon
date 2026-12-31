use std::net::{IpAddr, Ipv6Addr};

use laravel::http::middleware::Throttle;
use laravel::http::{Method, Middleware, Next, middleware};
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::config::proxy::Proxy;

const ADDRESS: &str = "x-visitor-address";
const KEY: &str = "x-front-key";

/// The visitor's IPv4 address or IPv6 `/64` network, for limits. Use it instead of `request.ip_network()`.
///
/// Our own address (`cloudflare/address`) passes visitors on, so there `request.ip_network()` is Cloudflare's, the same
/// for everyone. It names the visitor in a header, with a key that shows the header is really from us.
pub fn network(request: &Request) -> String {
    match passed_on(request) {
        Some(IpAddr::V6(address)) => {
            let network = u128::from(address) & !u128::from(u64::MAX);
            format!("{}/64", Ipv6Addr::from(network))
        }
        Some(IpAddr::V4(address)) => address.to_string(),
        None => request.ip_network(),
    }
}

/// Whether the request came through our own address.
fn came_through_front(request: &Request) -> bool {
    let config = laravel::config();
    let expected = config
        .section::<Proxy>()
        .front_key
        .as_deref()
        .filter(|key| !key.is_empty());
    let (Some(expected), Some(given)) = (expected, request.header(KEY)) else {
        return false;
    };
    // Compared as hashes, so the time it takes says nothing about the key.
    Sha256::digest(given) == Sha256::digest(expected)
}

fn passed_on(request: &Request) -> Option<IpAddr> {
    if !came_through_front(request) {
        return None;
    }
    let address: IpAddr = request.header(ADDRESS)?.parse().ok()?;
    Some(address.to_canonical())
}

/// Sends page visits at the address the hosting gave us on to our own. A login that starts at one address and ends at
/// the other fails, and Google always sends people back to our own.
#[middleware]
pub async fn use_our_address(request: Request, next: Next) -> Response {
    let config = laravel::config();
    let site = config.app.url.trim_end_matches('/');
    let host = request.host();
    let at_the_hosting =
        config.section::<Proxy>().hosting_host.as_ref() == Some(&host) && !site.ends_with(&format!("//{host}"));
    // The key too, so that a lost host header can't send someone in circles. An open page's own requests can't follow.
    if at_the_hosting
        && !came_through_front(&request)
        && request.method() == Method::GET
        && request.header("x-inertia").is_none()
    {
        let path = request.uri().path_and_query().map_or("/", |path| path.as_str());
        return Redirect::to(format!("{site}{path}")).into_response();
    }
    next.run(request).await
}

/// `Throttle` for pages that guests use: counts by the visitor's network, also behind our own address.
pub struct PerVisitor(pub Throttle);

impl Middleware for PerVisitor {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let throttle = self.0.clone().by(network(&request));
        throttle.handle(request, next).await
    }
}
