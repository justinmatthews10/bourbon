# Before the first production release

`release.yml` refuses to run until the GitHub variable `PRODUCTION_READY` is `true`. Set it once all of this is done.
None of it matters while production has no release and no data.

1. **Give backups their own storage.** A separate `bourbon-backups` bucket (30-day lock, 31-day expiry), its own R2 key, and
   its own Google service account for the backup job. Remove `bourbon-run-staging`'s access to the two `bourbon-r2-*` secrets.
   **Do this before Phase 3's photo uploads if they come first.** Staging then needs its own buckets and key too.
2. **Separate the staging and production deployers.** Two Google service accounts: production's usable only from `main` and
   `v*` tags, staging's only from `main` and `staging/**`. Today any branch can sign in as the one deployer.
3. **Replace the production secrets** (app key, database password, R2 key), since they existed before steps 1 and 2.
4. **Give the web app a database role that can't change tables.** Migrations keep the owner role; backups get a read-only one.
5. **Turn on nightly backups** in `backup.yml`: `schedule: [{ cron: '17 8 * * *' }]` (3:17 am Eastern, 4:17 in summer).
6. **Turn on email (story 0.4).** In `bin/deploy`: `MAIL_MAILER=resend`, `MAIL_FROM_ADDRESS` at a domain verified in Resend,
   and `RESEND_API_KEY` from the `bourbon-resend-api-key` secret. Without them, reset emails are only written to the log.
   Reset emails go out just after the page answers, and Cloud Run stops the processor at that moment. Add
   `--no-cpu-throttling` to the service (check the cost first), or emails can be minutes late. A failed send isn't retried:
   the person asks again.
7. **Keep reset links out of the hosting logs.** Cloud Run logs every address, and a reset link's address is its secret for
   up to an hour. Exclude `httpRequest.requestUrl:"/reset-password/"` from the `_Default` log sink. The app's own log
   leaves addresses out in production, except on warnings and errors.
8. **Turn on Google login.** `bin/deploy` doesn't pass `GOOGLE_CLIENT_ID` or `GOOGLE_CLIENT_SECRET` yet, so staging and
   production hide the button. Run `bin/setup-secrets google`, then add both to `bin/deploy`.
9. **Get the bourbon catalog onto the hosted site.** The container leaves out `data/`, so `catalog:import` can't run there yet.
10. **Give stock photos a public home.** The bourbon page reads them from the `public` disk, which on Cloud Run is wiped with
   the container. Before adding the first licensed photo, point that disk at `bourbon-public` and allow its address in
   `img-src` (`src/http/middleware/browser_protections.rs`). Until then every bourbon shows our drawing.
11. **After the release:** run `bin/setup-monitoring` (adds the uptime check) and `bin/restore-drill`, and time a rollback
   (target: under 5 minutes).

## After the first production deploy: make yourself the admin
Log in on the live site **with Google** first. That proves the email is yours, and ends the access of anyone who signed up
with it before you. The command refuses an email nobody has confirmed. Then run:
`gcloud run jobs execute bourbon-migrate --project bourbon-app-517519 --region us-east5 --args=user:promote-admin,YOUR_EMAIL --wait`
