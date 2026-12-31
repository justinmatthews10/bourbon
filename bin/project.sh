# shellcheck shell=bash disable=SC2034
# Where things live in the cloud. Sourced by the other bin scripts. Nothing here is secret.
project=bourbon-app-517519
project_number=216657127299
region=us-east5
# The app's name as people see it: pages, emails. The only place to change it for the hosted copies.
app_name="Bourbon Rack"
neon_project=falling-lab-10490886
r2_endpoint=https://d9e5d044e13f3cdccb3e07015e587356.r2.cloudflarestorage.com
# The free addresses at Cloudflare Pages: https://<name>.pages.dev (cloudflare/address/_worker.js has them too).
address_staging=bourbonrack-staging
address_production=bourbonrack
