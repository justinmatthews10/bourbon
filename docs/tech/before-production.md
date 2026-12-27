# Before the first production release

**Before every `v*` tag, run the full `bin/check` on the Mac on exactly that version.** GitHub doesn't run the browser tests for now.

`release.yml` refuses to run until the GitHub variable `PRODUCTION_READY` is `true`. Set it once all of this is done.
None of it matters while production has no release and no data.

1. **Give backups their own storage.** A separate `bourbon-backups` bucket (30-day lock, 31-day expiry), its own R2 key, and
   its own Google service account for the backup job. (`bourbon-run-staging` can't read the two
   `bourbon-r2-*` secrets any more: removed on 2026-12-27.)
   **Do this before turning on photos (step 12):** a locked bucket would refuse to delete a photo for 30 days.
2. **Separate the staging and production deployers.** Two Google service accounts: production's usable only from `main` and
   `v*` tags, staging's only from `main` and `staging/**`. Today any branch can sign in as the one deployer.
3. **Replace the production secrets** (app key, database password, R2 key), since they existed before steps 1 and 2.
   Give production its own Resend key too: staging and production share one today.
4. **Give the web app a database role that can't change tables.** Migrations keep the owner role; backups get a read-only one.
5. **Turn on nightly backups** in `backup.yml`: `schedule: [{ cron: '17 8 * * *' }]` (3:17 am Eastern, 4:17 in summer).
6. **Turn on email (story 0.4).** Set the GitHub variable `MAIL_FROM_ADDRESS_PRODUCTION` to an address at a domain verified in
   Resend. The key is stored already. Without it, reset emails are only written to the log.
   Reset emails go out just after the page answers, and Cloud Run stops the processor at that moment. Add
   `--no-cpu-throttling` to the service (check the cost first), or emails can be minutes late. A failed send isn't retried:
   the person asks again.
7. **Keep reset links out of the hosting logs.** Cloud Run logs every address, and a reset link's address is its secret for
   up to an hour. Exclude `httpRequest.requestUrl:"/reset-password/"` from the `_Default` log sink. The app's own log
   leaves addresses out in production, except on warnings and errors.
8. **Turn on Google login.** As in `staging-setup.md`, with a `bourbon-prod` client, the production address, and the GitHub
   variable `GOOGLE_CLIENT_ID_PRODUCTION`.
9. **Put the bourbon catalog on the hosted site.** The container has the drafts and the approved list. Staging does this
   by itself. For production: after a deploy, run the migrate job twice with other arguments: `catalog:import`, then `catalog:approve`. Both are safe to run again.
10. **Give stock photos a public home.** The bourbon page reads them from the `public` disk, which on Cloud Run is wiped with
   the container. Before adding the first licensed photo, point that disk at `bourbon-public` and allow its address in
   `img-src` (`src/http/middleware/browser_protections.rs`). Until then every bourbon shows our drawing.
11. **After the release:** run `bin/setup-monitoring` (adds the uptime check) and `bin/restore-drill`, and time a rollback
   (target: under 5 minutes).
12. **Turn on photos (story 2.6).** Until these are set, the photo controls are hidden and everything else works.
   - A private bucket for each of staging and production, without a lock, and a key for each that can read, write and delete in
     that bucket only. No public access.
   - In `bin/deploy`: `AWS_BUCKET`, `AWS_ENDPOINT` (`https://<account>.r2.cloudflarestorage.com`), `AWS_DEFAULT_REGION=auto` and
     `AWS_USE_PATH_STYLE_ENDPOINT=true`. From secrets: `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`.
   - On each bucket, a CORS rule (which websites may send files there): only that site's own address, method `PUT`, header
     `content-type`.
   - On each bucket, a lifecycle rule (storage deletes files by itself) for everything under `photo-uploads/`, after 1 day. If
     `AWS_PREFIX` is set, it goes in front: `<prefix>/photo-uploads/`. Never for `photos/`, which has the ones people keep. A
     file that finishes arriving after the app stopped waiting for it would otherwise stay for good, even after its owner
     deleted their account.
   - Check by hand on staging what R2 does with a slow upload: start one, and let it finish more than 15 minutes after its
     address was made. If R2 accepts it, look the next day whether the rule deleted it.
   - Check by hand on staging: add, replace and remove a photo, and that R2 refuses a file of another size than announced.
     Locally the stand-in refuses it. The server checks the size limit again either way.
   - Deleting files happens just after the page answers. Without `--no-cpu-throttling` (step 6) it can wait for the next visit.
   - Photos aren't in the nightly backups, which copy only the database. The owner chose that (`decisions.md` K).

## After the first production deploy: make yourself the admin
Log in on the live site **with Google** first. That proves the email is yours, and ends the access of anyone who signed up
with it before you. The command refuses an email nobody has confirmed. Then run:
`gcloud run jobs execute bourbon-migrate --project bourbon-app-517519 --region us-east5 --args=user:promote-admin,YOUR_EMAIL --wait`
