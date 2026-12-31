// Tests cloudflare/address/_worker.js without Cloudflare: node --test tests/scripts/address.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const source = readFileSync(new URL('../../cloudflare/address/_worker.js', import.meta.url));
const { default: worker } = await import(`data:text/javascript;base64,${source.toString('base64')}`);

async function visit(address, options = {}, env = { FRONT_KEY: 'the key' }) {
    const sent = [];
    const realFetch = globalThis.fetch;
    globalThis.fetch = async (url, init) => {
        sent.push({ url: url.href, ...init });
        return new Response('from the app', { status: 302, headers: { location: '/login' } });
    };
    try {
        const response = await worker.fetch(new Request(address, options), env);
        return { response, sent };
    } finally {
        globalThis.fetch = realFetch;
    }
}

test('passes a visit on to the app, with the visitor and the key', async () => {
    const { response, sent } = await visit('https://bourbonrack.pages.dev/friends?page=2', {
        headers: {
            'cf-connecting-ip': '203.0.113.7',
            'x-visitor-address': '198.51.100.1',
            'x-front-key': 'a guess',
            'x-forwarded-host': 'evil.example',
        },
    });
    assert.equal(response.status, 302);
    assert.equal(sent[0].url, 'https://bourbon-216657127299.us-east5.run.app/friends?page=2');
    assert.equal(sent[0].headers.get('x-visitor-address'), '203.0.113.7');
    assert.equal(sent[0].headers.get('x-front-key'), 'the key');
    assert.equal(sent[0].headers.get('x-forwarded-host'), 'bourbonrack.pages.dev');
    assert.equal(sent[0].redirect, 'manual');
    assert.equal(sent[0].cache, 'no-store');
});

test('staging goes to staging', async () => {
    const { sent } = await visit('https://bourbonrack-staging.pages.dev/');
    assert.equal(sent[0].url, 'https://bourbon-staging-216657127299.us-east5.run.app/');
});

test('other addresses, and an address without its key, never reach the app', async () => {
    const preview = await visit('https://1a2b3c.bourbonrack.pages.dev/');
    assert.deepEqual([preview.response.status, preview.sent.length], [404, 0]);
    const keyless = await visit('https://bourbonrack.pages.dev/', {}, {});
    assert.deepEqual([keyless.response.status, keyless.sent.length], [500, 0]);
});
