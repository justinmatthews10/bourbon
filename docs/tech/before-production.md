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
6. **After the release:** run `bin/setup-monitoring` (adds the uptime check) and `bin/restore-drill`, and time a rollback
   (target: under 5 minutes).
7. **Turn on Google login.** `bin/deploy` doesn't pass `GOOGLE_CLIENT_ID` or `GOOGLE_CLIENT_SECRET` yet, so staging and
   production hide the button. Run `bin/setup-secrets google`, then add both to `bin/deploy`.

## After the first production deploy: make yourself the admin
Log in on the live site **with Google** first. That proves the email is yours, and ends the access of anyone who signed up
with it before you. Then run:
`gcloud run jobs execute bourbon-migrate --project bourbon-app-517519 --region us-east5 --args=user:promote-admin,YOUR_EMAIL --wait`
