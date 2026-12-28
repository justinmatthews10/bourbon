import { existsSync, readFileSync } from 'node:fs';
import { parseEnv } from 'node:util';
import { defineConfig, devices } from '@playwright/test';

// Copies made by bin/worktree have their own database and port.
if (existsSync('.worktree.env')) process.loadEnvFile('.worktree.env');

// The app under test runs on its own port and database, so it never touches
// local dev data (8000) or the QA tester's instance (8001).
const port = Number(process.env.E2E_PORT ?? 8010);
const baseURL = `http://127.0.0.1:${port}`;
// Kept in the environment for the tests that run a console command (importDrafts in e2e/support.ts).
const databaseUrl = (process.env.E2E_DATABASE_URL ??= 'postgres://bourbon:bourbon@127.0.0.1:5432/bourbon_e2e');
// Each test process gets its own address. Otherwise all of them together trip the login and sign-up limits.
const address = `10.${(process.pid >> 16) & 255}.${(process.pid >> 8) & 255}.${process.pid & 255}`;
// Debug build in CI too: it reuses the test build, keeping CI under its 15-minute budget.
const binary = 'cargo run --quiet --';

// The hosted app has no `.env`, and neither has GitHub's computer. So nothing from `.env` counts here either, except the
// key: a setting only this Mac has can't hide a problem. To the app, an empty setting is a missing one.
const dotenv = existsSync('.env') ? parseEnv(readFileSync('.env', 'utf8')) : {};
const withoutDotenv = Object.fromEntries(
    Object.keys(dotenv).map((name) => [name, name === 'APP_KEY' ? dotenv[name]! : '']),
);

export default defineConfig({
    testDir: 'e2e',
    fullyParallel: true,
    forbidOnly: !!process.env.CI,
    retries: process.env.CI ? 1 : 0,
    reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
    use: {
        baseURL,
        extraHTTPHeaders: { 'x-forwarded-for': address },
        // Recording every test takes about a third of the time, so CI records only the second try.
        trace: process.env.CI ? 'on-first-retry' : 'retain-on-failure',
        screenshot: 'only-on-failure',
    },
    projects: [
        { name: 'chromium-phone', use: { ...devices['Pixel 7'], viewport: { width: 375, height: 812 } } },
        { name: 'chromium-desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1280, height: 800 } } },
        { name: 'webkit-iphone', use: { ...devices['iPhone 13'] } },
    ],
    webServer: {
        command: `${binary} migrate:fresh --seed --force && ${binary} serve`,
        url: `${baseURL}/up`,
        reuseExistingServer: !process.env.CI,
        timeout: 300_000,
        env: {
            ...withoutDotenv,
            DATABASE_URL: databaseUrl,
            SERVER_PORT: String(port),
            APP_ENV: 'testing',
            APP_NAME: 'Bourbon Rack',
            SESSION_COOKIE: 'bourbon_session',
            // The storage stand-in from compose.yaml, whatever `.env` says, so no test can reach real storage.
            AWS_ACCESS_KEY_ID: 'local-test-key',
            AWS_SECRET_ACCESS_KEY: 'local-test-secret',
            AWS_DEFAULT_REGION: 'auto',
            AWS_BUCKET: 'bourbon-private',
            AWS_ENDPOINT: 'http://127.0.0.1:8333',
            AWS_USE_PATH_STYLE_ENDPOINT: 'true',
            AWS_PREFIX: 'e2e',
            // Believes the address above, as it does behind the real host.
            TRUST_HOSTING_PROXY: 'true',
            // Fast password hashing, as in src/testing.rs. The real setting takes seconds in a debug build.
            BCRYPT_ROUNDS: '4',
            // Shows the Google button. The tests never go to Google.
            GOOGLE_CLIENT_ID: 'e2e',
            GOOGLE_CLIENT_SECRET: 'e2e',
            // Emails go to storage/logs, where the password reset test reads its link.
            MAIL_MAILER: 'log',
            QUEUE_CONNECTION: 'sync',
            LOG_CHANNEL: 'stderr,daily',
            LOG_LEVEL: 'info',
            LOG_STDERR_LEVEL: 'warn',
        },
    },
});
