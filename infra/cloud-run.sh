#!/bin/sh
# The hosted instance on Google Cloud: Cloud Run runs the release image, Cloud
# SQL holds the metadata, a Cloud Storage bucket holds the objects through its
# S3-compatible XML API (HMAC keys). docs/HOSTING.md says when to run what.
#
#   infra/cloud-run.sh [--dry-run] setup               one-time resources and secrets
#   infra/cloud-run.sh [--dry-run] deploy <version>    create or update the service
#   infra/cloud-run.sh [--dry-run] admin <version> <scion-server args...>
#   infra/cloud-run.sh [--dry-run] rollback [<revision>]
#
# Every command runs with the caller's own gcloud credentials. --dry-run prints
# each gcloud command instead of running it (and assumes nothing exists yet),
# so it needs neither gcloud nor credentials.
#
# Environment: SCION_GCP_PROJECT, SCION_GCP_REGION and SCION_BUCKET (a bucket
# name no one else has); for deploy, SCION_GITHUB_CLIENT_ID if browsers and
# `scn login` sign in with GitHub (its secret is the scion-github-client-secret
# secret, see docs/HOSTING.md).
#
# One Cloud Run instance, always on and never CPU-throttled: the serial land
# worker of each repository lives in the server process (docs/ARCHITECTURE.md,
# "Landing changes"), so there is exactly one process and it keeps running
# between requests. Cloud Run sends HTTP/2 without TLS (h2c) to one port; Caddy,
# in the same instance, sends gRPC there to the server's :7420 and everything
# else to the web interface's :8080, as deploy/Caddyfile does for the compose
# profile.
set -eu

SERVICE=scion
SQL_INSTANCE=scion
# The smallest dedicated-core Cloud SQL machine (1 vCPU, 3.75 GB).
SQL_TIER=db-custom-1-3840
# An Artifact Registry remote repository that pulls through from ghcr.io:
# Cloud Run does not pull from ghcr.io itself.
AR_REPO=ghcr
CADDY_IMAGE=docker.io/library/caddy:2

dry=false
if [ "${1:-}" = "--dry-run" ]; then
  dry=true
  shift
fi

usage() {
  sed -n '2,10p' "$0" >&2
  exit 2
}

die() {
  echo "cloud-run.sh: $*" >&2
  exit 1
}

need() {
  eval "[ -n \"\${$1:-}\" ]" || die "$1 is not set"
}

# Run one gcloud command, or print it under --dry-run.
run() {
  if $dry; then
    echo "$*"
  else
    "$@"
  fi
}

# True if the describe command finds the resource; under --dry-run, print it
# and answer no, so the creating command after it is printed too.
exists() {
  if $dry; then
    echo "$*"
    return 1
  fi
  "$@" >/dev/null 2>&1
}

# Create secret $1 with value $2, which is never printed.
secret() {
  if $dry; then
    echo "gcloud secrets create $1 --project $PROJECT --replication-policy automatic --data-file - <<< <value>"
  else
    printf '%s' "$2" | gcloud secrets create "$1" --project "$PROJECT" \
      --replication-policy automatic --data-file -
  fi
}

[ $# -ge 1 ] || usage
cmd=$1
shift

need SCION_GCP_PROJECT
need SCION_GCP_REGION
need SCION_BUCKET
PROJECT=$SCION_GCP_PROJECT
REGION=$SCION_GCP_REGION
BUCKET=$SCION_BUCKET
SA="scion-server@$PROJECT.iam.gserviceaccount.com"
CONNECTION="$PROJECT:$REGION:$SQL_INSTANCE"
IMAGE_BASE="$REGION-docker.pkg.dev/$PROJECT/$AR_REPO/tekeburak/scion-server"

setup() {
  run gcloud services enable run.googleapis.com sqladmin.googleapis.com \
    secretmanager.googleapis.com artifactregistry.googleapis.com storage.googleapis.com \
    --project "$PROJECT"

  if ! exists gcloud artifacts repositories describe "$AR_REPO" --location "$REGION" --project "$PROJECT"; then
    run gcloud artifacts repositories create "$AR_REPO" --location "$REGION" --project "$PROJECT" \
      --repository-format docker --mode remote-repository \
      --remote-docker-repo https://ghcr.io
  fi

  if ! exists gcloud iam service-accounts describe "$SA" --project "$PROJECT"; then
    run gcloud iam service-accounts create scion-server --project "$PROJECT" \
      --display-name "scion-server"
  fi
  run gcloud projects add-iam-policy-binding "$PROJECT" \
    --member "serviceAccount:$SA" --role roles/cloudsql.client --condition None

  # Backups and point-in-time recovery are the platform's (Phase 9 scope).
  if ! exists gcloud sql instances describe "$SQL_INSTANCE" --project "$PROJECT"; then
    run gcloud sql instances create "$SQL_INSTANCE" --project "$PROJECT" --region "$REGION" \
      --database-version POSTGRES_16 --edition ENTERPRISE --tier "$SQL_TIER" \
      --storage-auto-increase --backup-start-time 03:00 --enable-point-in-time-recovery
  fi
  if ! exists gcloud sql databases describe scion --instance "$SQL_INSTANCE" --project "$PROJECT"; then
    run gcloud sql databases create scion --instance "$SQL_INSTANCE" --project "$PROJECT"
  fi
  if ! exists gcloud secrets describe scion-database-url --project "$PROJECT"; then
    # Letters and digits only: it goes into a URL.
    password=$(openssl rand -hex 24)
    if $dry; then
      echo "gcloud sql users create scion --instance $SQL_INSTANCE --project $PROJECT --password <generated>"
    else
      gcloud sql users create scion --instance "$SQL_INSTANCE" --project "$PROJECT" \
        --password "$password"
    fi
    secret scion-database-url \
      "postgres://scion:$password@localhost/scion?host=/cloudsql/$CONNECTION"
  fi

  if ! exists gcloud storage buckets describe "gs://$BUCKET" --project "$PROJECT"; then
    run gcloud storage buckets create "gs://$BUCKET" --project "$PROJECT" --location "$REGION" \
      --uniform-bucket-level-access --public-access-prevention
  fi
  run gcloud storage buckets add-iam-policy-binding "gs://$BUCKET" \
    --member "serviceAccount:$SA" --role roles/storage.objectUser
  tab=$(printf '\t')
  if ! exists gcloud secrets describe scion-aws-access-key-id --project "$PROJECT"; then
    if $dry; then
      echo "gcloud storage hmac create $SA --project $PROJECT --format value(metadata.accessId,secret)"
      key="<access id>${tab}<secret>"
    else
      key=$(gcloud storage hmac create "$SA" --project "$PROJECT" \
        --format 'value(metadata.accessId,secret)')
    fi
    secret scion-aws-access-key-id "${key%%"$tab"*}"
    secret scion-aws-secret-access-key "${key#*"$tab"}"
  fi

  if ! exists gcloud secrets describe scion-token-key --project "$PROJECT"; then
    secret scion-token-key "$(openssl rand -hex 32)"
  fi

  for s in scion-database-url scion-aws-access-key-id scion-aws-secret-access-key scion-token-key; do
    run gcloud secrets add-iam-policy-binding "$s" --project "$PROJECT" \
      --member "serviceAccount:$SA" --role roles/secretmanager.secretAccessor
  done
}

# The Caddyfile of the ingress container: deploy/Caddyfile without TLS, since
# Cloud Run terminates it and sends h2c.
caddyfile() {
  cat <<'EOF'
{
	auto_https off
	admin off
	servers {
		protocols h1 h2c
	}
}
:8000 {
	@grpc header Content-Type application/grpc*
	handle @grpc {
		reverse_proxy h2c://127.0.0.1:7420 {
			flush_interval -1
		}
	}
	handle {
		reverse_proxy 127.0.0.1:8080
	}
}
EOF
}

# The service, as Cloud Run's YAML: the server and the Caddy in front of it.
service_yaml() {
  image="$IMAGE_BASE:$1"
  github_env=""
  if [ -n "${SCION_GITHUB_CLIENT_ID:-}" ]; then
    github_env="        - name: SCION_GITHUB_CLIENT_ID
          value: \"$SCION_GITHUB_CLIENT_ID\"
        - name: SCION_GITHUB_CLIENT_SECRET
          valueFrom:
            secretKeyRef: {name: scion-github-client-secret, key: latest}"
  fi
  cat <<EOF
apiVersion: serving.knative.dev/v1
kind: Service
metadata:
  name: $SERVICE
  labels:
    cloud.googleapis.com/location: $REGION
  annotations:
    run.googleapis.com/ingress: all
spec:
  template:
    metadata:
      annotations:
        autoscaling.knative.dev/minScale: "1"
        autoscaling.knative.dev/maxScale: "1"
        run.googleapis.com/cpu-throttling: "false"
        run.googleapis.com/cloudsql-instances: $CONNECTION
        run.googleapis.com/container-dependencies: '{"caddy":["scion-server"]}'
    spec:
      serviceAccountName: $SA
      timeoutSeconds: 3600
      containers:
      - name: caddy
        image: $CADDY_IMAGE
        ports:
        - name: h2c
          containerPort: 8000
        command: ["sh", "-c"]
        args: ['printf "%s" "\$CADDYFILE" > /tmp/Caddyfile && exec caddy run --config /tmp/Caddyfile --adapter caddyfile']
        env:
        - name: CADDYFILE
          value: |
$(caddyfile | sed 's/^/            /')
        resources:
          limits: {cpu: "1", memory: 256Mi}
      - name: scion-server
        image: $image
        args: ["--web", "0.0.0.0:8080"]
        env:
        - name: SCION_LISTEN
          value: 0.0.0.0:7420
        - name: AWS_ENDPOINT
          value: https://storage.googleapis.com
        - name: AWS_REGION
          value: auto
        - name: AWS_BUCKET
          value: $BUCKET
        - name: DATABASE_URL
          valueFrom:
            secretKeyRef: {name: scion-database-url, key: latest}
        - name: AWS_ACCESS_KEY_ID
          valueFrom:
            secretKeyRef: {name: scion-aws-access-key-id, key: latest}
        - name: AWS_SECRET_ACCESS_KEY
          valueFrom:
            secretKeyRef: {name: scion-aws-secret-access-key, key: latest}
        - name: SCION_TOKEN_KEY
          valueFrom:
            secretKeyRef: {name: scion-token-key, key: latest}
$github_env
        resources:
          limits: {cpu: "2", memory: 2Gi}
        startupProbe:
          tcpSocket: {port: 8080}
          periodSeconds: 2
          failureThreshold: 60
  traffic:
  - latestRevision: true
    percent: 100
EOF
}

deploy() {
  [ $# -eq 1 ] || usage
  if [ -n "${SCION_GITHUB_CLIENT_ID:-}" ]; then
    run gcloud secrets add-iam-policy-binding scion-github-client-secret --project "$PROJECT" \
      --member "serviceAccount:$SA" --role roles/secretmanager.secretAccessor
  fi
  if $dry; then
    echo "gcloud run services replace - --project $PROJECT --region $REGION <<EOF"
    service_yaml "$1"
    echo "EOF"
  else
    service_yaml "$1" | gcloud run services replace - --project "$PROJECT" --region "$REGION"
  fi
  # Anyone may reach the address; the server decides what each caller may do.
  run gcloud run services add-iam-policy-binding "$SERVICE" --project "$PROJECT" \
    --region "$REGION" --member allUsers --role roles/run.invoker
  run gcloud run services describe "$SERVICE" --project "$PROJECT" --region "$REGION" \
    --format 'value(status.url)'
}

# An operator command (grant, revoke, backfill) as a Cloud Run job on the
# stores the service uses; its output is in the execution's log.
admin() {
  [ $# -ge 2 ] || usage
  version=$1
  shift
  args=$(printf '%s,' "$@")
  run gcloud run jobs deploy scion-admin --project "$PROJECT" --region "$REGION" \
    --image "$IMAGE_BASE:$version" --service-account "$SA" \
    --set-cloudsql-instances "$CONNECTION" --max-retries 0 \
    --set-env-vars "AWS_ENDPOINT=https://storage.googleapis.com,AWS_REGION=auto,AWS_BUCKET=$BUCKET" \
    --set-secrets "DATABASE_URL=scion-database-url:latest,AWS_ACCESS_KEY_ID=scion-aws-access-key-id:latest,AWS_SECRET_ACCESS_KEY=scion-aws-secret-access-key:latest,SCION_TOKEN_KEY=scion-token-key:latest"
  run gcloud run jobs execute scion-admin --project "$PROJECT" --region "$REGION" \
    --wait --args "${args%,}"
}

# Send all traffic to <revision>, or to the revision before the newest one.
rollback() {
  if [ $# -eq 1 ]; then
    revision=$1
  elif $dry; then
    echo "gcloud run revisions list --service $SERVICE --project $PROJECT --region $REGION --sort-by ~metadata.creationTimestamp --limit 2 --format value(metadata.name)"
    revision="<previous revision>"
  else
    revision=$(gcloud run revisions list --service "$SERVICE" --project "$PROJECT" \
      --region "$REGION" --sort-by '~metadata.creationTimestamp' --limit 2 \
      --format 'value(metadata.name)' | sed -n 2p)
    [ -n "$revision" ] || die "no previous revision of $SERVICE"
  fi
  run gcloud run services update-traffic "$SERVICE" --project "$PROJECT" --region "$REGION" \
    --to-revisions "$revision=100"
}

case $cmd in
  setup) [ $# -eq 0 ] || usage; setup ;;
  deploy) deploy "$@" ;;
  admin) admin "$@" ;;
  rollback) [ $# -le 1 ] || usage; rollback "$@" ;;
  *) usage ;;
esac
