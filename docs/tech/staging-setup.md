# Setting up staging

Staging is the test copy of the app online: <https://bourbon-staging-216657127299.us-east5.run.app>. Merging to `main` deploys to
it. Anyone who knows the address can open it and sign up. The live site (production) is separate: see `before-production.md`.

A deploy to staging also loads the approved bourbons (`catalog:import`, then `catalog:approve`). That's safe to repeat.

## Google login (needed to become the admin)
1. In the Google Cloud console, project `bourbon-app-517519`, open **Google Auth Platform → Clients** and make a client of type
   **Web application** named `bourbon-staging`. Under **Authorized redirect URIs** add exactly:
   `https://bourbon-staging-216657127299.us-east5.run.app/auth/google/callback`
2. Under **Audience**, while the app is in testing, add your own Google address as a test user.
3. In your own terminal, run `bin/setup-secrets google` and paste the client secret when asked. It also asks for the production
   one; press Ctrl-C there if you don't have it yet. The staging one is already stored by then.
4. The client ID isn't secret. Store it as a GitHub variable: `gh variable set GOOGLE_CLIENT_ID_STAGING`, then paste it.

Do step 3 before step 4: a deploy fails if the ID is set and the secret isn't there. Without both, the Google button is hidden.

A new GitHub variable counts from the next deploy. To start one: GitHub → **Actions → deploy →** the latest run on `main` →
**Re-run all jobs**.

## Reset emails (optional on staging)
The key is stored already. Emails start with the first deploy after the sender address is set: `gh variable set MAIL_FROM_ADDRESS_STAGING`. The address
must be at a domain verified in Resend. Check in Resend what its own test address may send to if there is no domain yet.
Until then, reset emails are only written to the log, so a forgotten password on staging can't be reset by its owner.
Emails can be minutes late: `before-production.md`, step 6. Before turning them on, read step 7 there too, about reset links in logs.

## After the first deploy
1. Open the site and log in **with Google**.
2. Make yourself the admin:
   `gcloud run jobs execute bourbon-staging-migrate --project bourbon-app-517519 --region us-east5 --args=user:promote-admin,YOUR_EMAIL --wait`
3. Search for "Blanton's" to see that the bourbons are there.

Photos stay hidden until storage is set up (`before-production.md`, step 12).
