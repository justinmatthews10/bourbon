import { defineConfig, devices } from '@playwright/test';

// The app under test runs on its own port and database, so it never touches
// local dev data (8000) or the QA tester's instance (8001).
const port = Number(process.env.E2E_PORT ?? 8010);
const baseURL = `http://127.0.0.1:${port}`;
const databaseUrl = process.env.E2E_DATABASE_URL ?? 'postgres://bourbon:bourbon@127.0.0.1:5432/bourbon_e2e';
// Debug build in CI too: it reuses the test build, keeping CI under its 15-minute budget.
const binary = 'cargo run --quiet --';

export default defineConfig({
    testDir: 'e2e',
    fullyParallel: true,
    forbidOnly: !!process.env.CI,
    retries: process.env.CI ? 1 : 0,
    reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
    use: {
        baseURL,
        trace: 'retain-on-failure',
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
            DATABASE_URL: databaseUrl,
            SERVER_PORT: String(port),
            APP_ENV: 'testing',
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
