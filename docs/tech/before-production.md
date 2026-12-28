# Before the first production release

**Before every `v*` tag, run the full `bin/check` on the Mac on exactly that version.** GitHub doesn't run the browser tests for now.

`release.yml` refuses to run until the GitHub variable `PRODUCTION_READY` is `true`. Set it once all of this is done.
None of it matters while production has no release and no data.

The scripts below show what they would change and change nothing until you add `--apply`. What exists already is skipped, so
they are safe to run again. `bin/setup-secrets` asks before it starts, and only the owner runs it: it handles passwords and keys.

1. **Separate accounts.** `bin/setup-production accounts`: one deployer each for staging, production and backups, and one
   account each for changing staging's tables, changing production's tables and running the backup. GitHub can sign in as
   production's deployer only from a `v*` tag, as staging's only from `main` and `staging/**`, as the backup's only from `main`.
   A deployer that may start something as an account can use what that account can read, so each gets only its own.
2. **Storage.** `bin/setup-production storage`: `db-backups` (30-day lock, 31-day expiry), `photos-staging` and
   `photos-production` (no lock, unfinished uploads deleted after a day, files accepted only from that site's own address).
   The photo buckets have no lock, because a locked one would refuse to delete someone's photo.
   Run it again when the address of production changes (`SITE_HOST_PRODUCTION`).
3. **Keep reset links out of the hosting logs.** `bin/setup-production logs`. Cloud Run logs every address, and a reset link's
   address is its secret for up to an hour. The app's own log leaves addresses out in production, except on warnings and errors.
   Not covered: Google's request traces, a sample of visits that only people with access to the project can see, may hold such an
   address too. Look at that before turning on email (step 7).
4. **Take the old deployer's rights, then replace the production secrets.** Deploy staging with the new accounts, then run
   `bin/setup-production retire-deployer` (it refuses before that deploy) and remove the `GCP_DEPLOY_SA` variable on GitHub. Only
   then replace the app key and the database password: until now any branch could reach them. First reset the password
   of `neondb_owner` on Neon's `main` branch. Then `REPLACE=bourbon-prod-database-url bin/setup-secrets core`, and the same
   with `bourbon-prod-app-key`.
5. **Database roles.** `bin/setup-secrets database` makes `web` (rows only, can't change tables) and `backup` (can only read),
   from `docker/database/roles.sql`. Then set the GitHub variable `DATABASE_ROLES_STAGING` to `on`, deploy staging and try it. For
   production set `DATABASE_ROLES_PRODUCTION`: a release refuses to run without it. A role's rights reach tables that later migrations make.
6. **Backups.** Make an R2 key for `db-backups` only (read and write), run `bin/setup-secrets backup`, then start `backup.yml` by
   hand once. When that is green, set the GitHub variable `NIGHTLY_BACKUPS` to `on`: every night at 3:17 am Eastern (4:17 in summer).
7. **Turn on email (story 0.4).** Needs a domain, so it waits for the app's name. Verify the domain in Resend, run
   `bin/setup-secrets mail` with a key that can only send, and set `MAIL_FROM_ADDRESS_PRODUCTION`. Without it, reset emails are
   only written to the log. Cloud Run stops the processor once a page has answered, so everyone who asks for a reset waits 3
   seconds (`RESET_EMAIL_WAIT_MS`) while the email leaves. The alternative, `--no-cpu-throttling`, costs about $45 a month for each
   copy of the app that stays awake, which the uptime check would cause. A failed send isn't retried: the person asks again.
8. **Turn on Google login.** As in `staging-setup.md`, with a `bourbon-prod` client, the production address, and the GitHub
   variable `GOOGLE_CLIENT_ID_PRODUCTION`.
9. **Put the bourbon catalog on the hosted site.** The container has the drafts and the approved list. Staging does this
   by itself. For production: after a deploy, run the migrate job twice with other arguments: `catalog:import`, then `catalog:approve`. Both are safe to run again.
10. **Give stock photos a public home.** The bourbon page reads them from the `public` disk, which on Cloud Run is wiped with
   the container. Before adding the first licensed photo, point that disk at `bourbon-public` and allow its address in
   `img-src` (`src/http/middleware/browser_protections.rs`). Until then every bourbon shows our drawing.
11. **After the release:** run `bin/setup-monitoring` (adds the uptime check) and `bin/restore-drill`, and time a rollback
   (target: under 5 minutes).
12. **Turn on photos (story 2.6).** Until then the photo controls are hidden and everything else works.
   - Make an R2 key for each photo bucket (read and write, that bucket only) and run `bin/setup-secrets photos`. Then set the GitHub
     variable `PHOTO_BUCKET_STAGING` to `photos-staging`, deploy, and do the two checks below. For production:
     `PHOTO_BUCKET_PRODUCTION`.
   - If `AWS_PREFIX` is ever set, it goes in front of the clean-up rule: `<prefix>/photo-uploads/`. Never add one for `photos/`,
     which has the ones people keep. A file that finishes arriving after the app stopped waiting for it would otherwise stay
     for good, even after its owner deleted their account.
   - Check by hand on staging what R2 does with a slow upload: start one, and let it finish more than 15 minutes after its
     address was made. If R2 accepts it, look the next day whether the rule deleted it.
   - Check by hand on staging: add, replace and remove a photo, and that R2 refuses a file of another size than announced.
     Locally the stand-in refuses it. The server checks the size limit again either way.
   - Deleting files happens just after the page answers. Cloud Run stops the processor then, so it can wait for the next visit.
   - Photos aren't in the nightly backups, which copy only the database. The owner chose that (`decisions.md` K).

13. **Take the web app's old rights.** `bin/setup-production retire-owner`, after steps 5 and 6. It refuses while anything that
   runs still needs them. After it, rolling back to a version from before step 5 no longer works.

**The name** is Bourbon Rack for now (`decisions.md` L). `app_name` in `bin/project.sh` is the only place for the hosted app's name.
Google's login screen still says "Bourbon": change it under Branding in the Google Auth Platform, once there is a domain. An own domain goes in the GitHub variable
`SITE_HOST_PRODUCTION`; the address that Google gave the app keeps working beside it. Accounts and buckets made here have neutral names.

**Left as it is:** someone who can push a `staging/**` branch can also store images, including ones tagged as tested. Branch
protection needs a paid GitHub plan, and only the owner can push today.

## After the first production deploy: make yourself the admin
Log in on the live site **with Google** first. That proves the email is yours, and ends the access of anyone who signed up
with it before you. The command refuses an email nobody has confirmed. Then run:
`gcloud run jobs execute bourbon-migrate --project bourbon-app-517519 --region us-east5 --args=user:promote-admin,YOUR_EMAIL --wait`
