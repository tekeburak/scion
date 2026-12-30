# Hosting

The hosted instance runs on Google Cloud: **Cloud Run** runs the released server image,
**Cloud SQL** (Postgres 16) holds the metadata, and a **Cloud Storage** bucket holds the
objects through its S3-compatible XML API with an HMAC key. One `https://` address serves both
`scn` (gRPC) and the web interface. `infra/cloud-run.sh` creates and updates all of it; nothing
in this repository runs it. The owner runs the commands below with their own credentials.

To run a server on a machine of your own instead, use the production compose profile
(`deploy/compose.prod.yml`, see the README).

## How it fits together

```text
scn / browser ──https──▶ Cloud Run (TLS) ──h2c──▶ caddy :8000 ─┬─ application/grpc ─▶ scion-server :7420
                                                               └─ everything else ──▶ scion-server :8080 (web, /api/v1)
scion-server ──unix socket──▶ Cloud SQL        scion-server ──https (S3 XML API)──▶ Cloud Storage
```

- **One instance, always on.** Each repository's serial land worker lives in the server
  process, so the service runs exactly one instance (`minScale` = `maxScale` = 1) with CPU
  that is not throttled between requests. Long blob streams get Cloud Run's longest request
  timeout, one hour.
- **One port.** Cloud Run sends HTTP/2 without TLS to one port of one container. A Caddy
  container in the same instance takes it and routes by content type, as `deploy/Caddyfile`
  does in the compose profile.
- **The image** comes through an Artifact Registry remote repository (`ghcr`) that pulls
  `ghcr.io/tekeburak/scion-server:<version>` on first use; Cloud Run does not pull from
  ghcr.io itself. The package on ghcr.io must be public.
- **Secrets** live in Secret Manager and reach the server as environment variables:
  `scion-database-url`, `scion-aws-access-key-id`, `scion-aws-secret-access-key`,
  `scion-token-key`, and `scion-github-client-secret` when GitHub sign-in is on.
- **Backups** are Cloud SQL's: daily backups and point-in-time recovery are switched on when the
  instance is created. Objects are never overwritten or deleted, so the bucket needs none.

## Before the first deploy

Install the Google Cloud CLI (https://cloud.google.com/sdk/docs/install), sign in, and pick a
project with billing enabled:

```sh
gcloud auth login
export SCION_GCP_PROJECT=<project id>
export SCION_GCP_REGION=<region, e.g. europe-west1>
export SCION_BUCKET=<a bucket name no one has, e.g. scion-objects-<project id>>
```

Every command below reads these three. Add `--dry-run` after the script name to see the
`gcloud` commands a step would run without running them:

```sh
infra/cloud-run.sh --dry-run setup
```

## First deploy

1. **Create the resources and secrets** (APIs, the `ghcr` remote repository, the
   `scion-server` service account, the Cloud SQL instance, database and user, the bucket and
   its HMAC key, the token key). It skips whatever already exists, so it can be run again. The
   Cloud SQL instance takes several minutes.

   ```sh
   infra/cloud-run.sh setup
   ```

2. **Deploy a release.** The version is a release tag without its `v`. The command prints the
   service's address, `https://scion-<hash>.<region>.run.app`.

   ```sh
   infra/cloud-run.sh deploy <version>
   export SCION_URL=$(gcloud run services describe scion --project "$SCION_GCP_PROJECT" \
       --region "$SCION_GCP_REGION" --format 'value(status.url)')
   ```

   If your organization forbids `allUsers` on Cloud Run, the `add-iam-policy-binding` step
   fails and the address answers 403 to everyone; the organization policy
   `iam.allowedPolicyMemberDomains` has to allow it for this project.

3. **Make yourself the first admin**, so you may create repositories, and get a token to log in
   with until GitHub sign-in is set up. `admin` runs the server's operator command as a Cloud
   Run job on the same stores (its output is in the job's log); `token` needs only the token
   key, so it runs on your machine and the token appears in no log. (On macOS, where releases
   carry `scn` only, run `infra/cloud-run.sh admin <version> token ...` instead and read the
   token from the job's log.)

   ```sh
   infra/cloud-run.sh admin <version> grant '*' github:<your login> admin
   export SCN_TOKEN=$(SCION_TOKEN_KEY=$(gcloud secrets versions access latest \
       --secret scion-token-key --project "$SCION_GCP_PROJECT") \
       scion-server token github:<your login> --ttl 12h)
   ```

4. **Check it end to end**: create a repository, clone it, commit and land.

   ```sh
   scn init "$SCION_URL" hello
   scn clone "$SCION_URL" hello && cd hello
   echo hi > README.md && scn add README.md
   scn commit --land -m "first commit" --author "You <you@example.com>"
   ```

   Landing writes the first objects through the bucket's S3 API, so this also checks the HMAC
   key and the bucket.

## GitHub sign-in

Create a GitHub OAuth app (GitHub → Settings → Developer settings → OAuth Apps) with:

- **Homepage URL**: `$SCION_URL`
- **Authorization callback URL**: `$SCION_URL/login/callback`
- **Enable Device Flow**: on (for `scn login`)

Store its client secret and deploy again with its client id; `scn login "$SCION_URL"` then
signs in with GitHub instead of `SCN_TOKEN`:

```sh
printf '%s' '<client secret>' | gcloud secrets create scion-github-client-secret \
    --project "$SCION_GCP_PROJECT" --replication-policy automatic --data-file -
SCION_GITHUB_CLIENT_ID=<client id> infra/cloud-run.sh deploy <version>
```

From then on, always deploy with `SCION_GITHUB_CLIENT_ID` set: a deploy without it turns
GitHub sign-in off. If the address changes (a custom domain), change the callback URL to match.

## Upgrade

```sh
SCION_GITHUB_CLIENT_ID=<client id> infra/cloud-run.sh deploy <new version>
```

`deploy` replaces the service with one that runs the new image; Cloud Run starts the new
revision, waits for the server to listen, then moves all traffic to it. The server migrates the
database when it starts. Because there is one instance, requests in flight when the old one
stops fail and `scn` reports them; a land that was in progress is finished by the new server
(docs/ARCHITECTURE.md, "Crash recovery").

## Rollback

```sh
infra/cloud-run.sh rollback              # the revision before the newest one
infra/cloud-run.sh rollback <revision>   # a named one, from:
gcloud run revisions list --service scion --project "$SCION_GCP_PROJECT" --region "$SCION_GCP_REGION"
```

Rollback moves all traffic to an earlier revision; the next `deploy` moves it back to the
newest. An older server refuses to start on a database that a newer one has migrated, so roll
back only between releases with the same migrations
(`git diff --stat v<old> v<new> -- migrations/` is empty); otherwise restore the database
from the backup taken before the upgrade (`gcloud sql backups list --instance scion`).

## Rotating the token key

`SCION_TOKEN_KEY` signs every token. Rotating it signs everyone out: browsers and `scn` log in
again, and every service principal's token must be issued again.

```sh
openssl rand -hex 32 | tr -d '\n' | gcloud secrets versions add scion-token-key \
    --project "$SCION_GCP_PROJECT" --data-file -
SCION_GITHUB_CLIENT_ID=<client id> infra/cloud-run.sh deploy <current version>
```

The deploy starts a new revision, which reads the new key. Afterwards, disable the old secret
version (`gcloud secrets versions list scion-token-key`, then
`gcloud secrets versions disable <n> --secret scion-token-key`). The HMAC key and the GitHub
client secret rotate the same way: add a version to their secret and deploy; then delete the
old HMAC key (`gcloud storage hmac list`, `gcloud storage hmac update <id> --deactivate`,
`gcloud storage hmac delete <id>`).

## Operator commands

`grant`, `revoke` and `backfill` run as a Cloud Run job with the service's stores:

```sh
infra/cloud-run.sh admin <version> grant <repo> github:<login> writer
infra/cloud-run.sh admin <version> backfill <repo> path_history
```

Arguments cannot contain commas (they are passed to the job comma-separated).
