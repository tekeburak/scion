---
name: Bug report
about: Something Scion does that it should not, or fails to do
labels: bug
---

**What happened**

**What you expected**

**How to reproduce**
<!-- Commands, a minimal repository or test, and the output. -->

**Environment**
- Version: <!-- `scn --version` and `scion-server --version` (or the web interface's footer); release builds name their commit, for a build from source add the commit you built -->
- Surface: `scn` / web interface / HTTP/JSON API / MCP server / `scion-ingest` / `scion-server` operator command (`grant`, `revoke`, `token`, `backfill`) / `scripts/install.sh` or a release archive
- OS:
- Storage: Postgres + S3 (compose stack) / production compose profile / Google Cloud (`infra/cloud-run.sh`: Cloud SQL + Cloud Storage) / other Postgres + S3 / in-memory stores (tests and `scion-sim` only; `scion-server` always needs Postgres)
