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
4. **New secrets for staging.** `bin/setup-secrets staging`. Each account gets one secret, a file with all it needs, and the site
   gets a database login that can't change tables (`docker/database/roles.sql`; its rights reach tables that later migrations
   make). Then set the GitHub variable `OWN_SECRETS_STAGING` to `on`, deploy staging and try it. To go back: remove the variable
   and deploy.
5. **Take the old deployer's rights, then make production's secrets.** `bin/setup-production retire-deployer` refuses until
   staging was deployed by its new account. Then remove the `GCP_DEPLOY_SA` variable on GitHub. Only now reset the password of
   `neondb_owner` on Neon's `main` branch, because until now any branch of the repository could reach it. Make the
   production Google login (step 8), then run `bin/setup-secrets production`. Everything in it is new.
6. **Backups.** Make an R2 key for `db-backups` only (read and write), run `bin/setup-secrets backup`, then start `backup.yml` by
   hand once. When that is green, set the GitHub variable `NIGHTLY_BACKUPS` to `on`: every night at 3:17 am Eastern (4:17 in summer).
   GitHub's timer didn't start it on the first night, so don't count on nightly backups until Phase 8 (`harness.md`).
   Run `bin/setup-secrets production` first, so the database has its roles.
7. **Email (story 0.4) starts switched off.** Nothing gets bought (the user, 2026-12-27), so there is no domain, and Resend sends
   to other people only from a domain you own. Google login works without email. The page for a
   forgotten password says so, and points people with a Gmail address to Google login, which opens the same account.
   To turn it on for free later: a separate Gmail account with an app password. See "Email without a domain" below.
   Cloud Run stops the processor once a page has answered, so with email on, everyone who asks for a reset waits 3 seconds
   (`RESET_EMAIL_WAIT_MS`) while the email leaves. `--no-cpu-throttling` would cost about $45 a month. A failed send isn't retried.
8. **Turn on Google login.** As in `staging-setup.md`, with a `bourbon-prod` client, the production address, and the GitHub
   variable `GOOGLE_CLIENT_ID_PRODUCTION`.
9. **Put the bourbon catalog on the hosted site.** The container has the drafts and the approved list. Staging does this
   by itself. For production: after a deploy, run the migrate job twice with other arguments: `catalog:import`, then `catalog:approve`. Both are safe to run again. Then `catalog:prices` with the date of the list, `2026-12-01` for the first one (`docs/product/catalog.md`). It needs the user's yes.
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

13. **Delete the old secrets.** `bin/setup-production retire-secrets`, after steps 4 to 6. It refuses while anything that runs
   still needs them. **This can't be undone**, and rolling back to a version from before step 4 no longer works after it.
   Deleting a stored key doesn't switch it off. So also revoke the old R2 key and the old Resend key (both called `bourbon-app`)
   at Cloudflare and Resend. Then reset the password of `neondb_owner` on Neon's `staging` branch, run
   `REPLACE=DATABASE_URL bin/setup-secrets staging`, and deploy staging.

**The privacy page** (`resources/js/pages/Privacy.tsx`) says what is kept, where and for how long. Change it, and its date, in the same
change as the code or setting it describes: turning on email (step 7) adds a company that gets addresses, for one. The photo parts appear by themselves with step 12.
Both pages show the GitHub variable `CONTACT_EMAIL`, which everyone can read. The live site isn't released without it.

**The name** is Bourbon Rack for now (`decisions.md` L). `app_name` in `bin/project.sh` is the only place for the hosted app's name.
Google's login screen still says "Bourbon": change it under Branding in the Google Auth Platform. The live site uses the free address that Google gives it. If
there is another address, it goes in the GitHub variable `SITE_HOST_PRODUCTION`, and Google's address sends page visits on to it. Accounts and buckets made here have neutral names.

## A readable address for free: bourbonrack.pages.dev
Cloudflare Pages gives it, and `cloudflare/address/_worker.js` passes every visit on to Cloud Run. The free plan allows 100,000 requests a
day and stops there, so it can't send a bill. Firebase's `web.app` was the other choice. It drops all cookies but one, which ends "Keep me
logged in", and adding Firebase to a Google project can't be undone. Staging first, then the same with `production`:

1. `bin/setup-production address --apply` claims `bourbonrack.pages.dev` and `bourbonrack-staging.pages.dev`. A name can be taken: then it stops and says so.
2. `bin/setup-secrets address staging`. Without this key, everyone at the new address shares one limit on login tries. Staging needs `OWN_SECRETS_STAGING` on.
3. `bin/deploy-address staging`. Until step 5, the app refuses visits there.
4. In Google Auth Platform → Clients, add `https://bourbonrack-staging.pages.dev/auth/google/callback` to staging's client. Keep the old one.
5. `gh variable set SITE_HOST_STAGING --body bourbonrack-staging.pages.dev`, then `bin/setup-production storage --apply` (photos), then deploy.
6. Check: log in with "Keep me logged in" and with Google, add a photo, open the old address. Is a friend link at the new address?

To go back: delete the variable and deploy. Everyone logs in once more at a new address.

## What it costs: aim for $0 a month
Free amounts per month, looked up on 2026-12-27, for about 20 friends. The estimates are ours.

| Service | Free | We'd use | What could cost money |
|---|---|---|---|
| Cloud Run | 2 million requests, 180,000 processor-seconds, 360,000 GiB-seconds, 1 GB sent out from North America | a few percent | Nonstop traffic: $0.000024 per processor-second, so at most about $125 for two copies busy all month |
| Neon (staging and production together) | 100 hours of a full processor (about 400 hours awake at the smallest size), 1 GB, 5 GB sent out | awake while someone uses it, plus the hourly clean-up | Nothing. Over the limit the database stops until the next month |
| R2 | 10 GB, 1 million writes, 10 million reads | backups under 1 GB; a photo is at most 2 MB, so about 5,000 photos fit | Over 10 GB: $0.015 per GB |
| Artifact Registry (app images) | 0.5 GB | 0.36 GB now, more once production has its own | $0.10 per GB: a few cents |
| Secret Manager | 6 secret versions, 10,000 reads | 5, one per account. Until step 13 the 8 old ones are there too | $0.06 for each above 6: up to about $0.42 a month until step 13 |
| Logs, uptime check | 50 GiB, 1 million checks | well under 1% | Google may charge for alerts from September 2027 |
| GitHub Actions (private repository) | 2,000 minutes | 244 in December so far; backups add about 60 | Stops at the limit while the spending limit is $0 (check it once under Billing) |

Google has no hard spending limit. What holds costs down: at most 2 copies of each app (`--max-instances 2`), and the $1 budget that
emails at 50%, 90% and 100%. An alert doesn't stop anything, so on an unexpected one, look the same day.

Sources: [Cloud Run](https://cloud.google.com/run/pricing), [Neon](https://neon.com/faqs/free-plan-limits-and-quotas),
[R2](https://developers.cloudflare.com/r2/pricing/), [Artifact Registry](https://cloud.google.com/artifact-registry/pricing),
[Secret Manager](https://cloud.google.com/secret-manager/pricing), [logs and checks](https://cloud.google.com/products/observability/pricing),
[GitHub](https://github.com/pricing).

## Email without a domain
| | Works for | Limit | Against it |
|---|---|---|---|
| **Off, Google login only** (start here) | everyone with a Google account | none | Someone with only a password who forgets it can't get back in by themselves |
| **Separate Gmail account, app password** (next) | everyone | [500 a day](https://support.google.com/mail/answer/22839), maybe less through an app | Google advises against app passwords and can lock an account that sends oddly. The framework has no SMTP (the usual way to hand over email), so we'd add a small part for it |
| Brevo, checking one address | everyone | 300 a day | It [replaces a Gmail sender](https://help.brevo.com/hc/en-us/articles/14925263522578) with an address of its own, which looks like a scam in a password email |
| SMTP2GO, checking one address | not with Gmail, probably | | [Refuses addresses whose provider protects them](https://support.smtp2go.com/hc/en-gb/articles/9150216032537), as Gmail does |
| Resend without a domain | only the account's owner | 100 a day | No use for other people |

Use a new Gmail account, never a personal one: its app password opens the whole mailbox. Port 465 or 587 is open from Google Cloud.

**Left as it is:** someone who can push a `staging/**` branch can also store images, including ones tagged as tested. Branch
protection needs a paid GitHub plan, and only the owner can push today.

## After the first production deploy: make yourself the admin
Log in on the live site **with Google** first. That proves the email is yours, and ends the access of anyone who signed up
with it before you. The command refuses an email nobody has confirmed. Then run:
`gcloud run jobs execute bourbon-migrate --project bourbon-app-517519 --region us-east5 --args=user:promote-admin,YOUR_EMAIL --wait`
