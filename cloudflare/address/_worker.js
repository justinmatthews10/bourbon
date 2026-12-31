// The site's own free address: Cloudflare Pages runs this for every visit and passes it on to the app on Cloud Run.
// bin/deploy-address puts it online. If Cloudflare gave the project a longer name, change it here too.
const apps = {
    'bourbonrack.pages.dev': 'bourbon-216657127299.us-east5.run.app',
    'bourbonrack-staging.pages.dev': 'bourbon-staging-216657127299.us-east5.run.app',
};

export default {
    async fetch(request, env) {
        const url = new URL(request.url);
        const site = url.hostname;
        const app = Object.hasOwn(apps, site) ? apps[site] : null;
        // Cloudflare also gives every upload an address of its own. The app doesn't know those.
        if (!app) return new Response('Not found', { status: 404 });
        if (!env.FRONT_KEY) return new Response('FRONT_KEY is missing', { status: 500 });

        url.protocol = 'https:';
        url.host = app;
        const headers = new Headers(request.headers);
        headers.set('x-forwarded-host', site);
        // The app counts login tries by this, and believes it because of the key (src/http/visitor.rs).
        headers.set('x-visitor-address', request.headers.get('cf-connecting-ip') ?? '');
        headers.set('x-front-key', env.FRONT_KEY);

        return fetch(url, {
            method: request.method,
            headers,
            body: request.body,
            // Redirects are for the browser, and nothing private may stay in Cloudflare's cache.
            redirect: 'manual',
            cache: 'no-store',
        });
    },
};
