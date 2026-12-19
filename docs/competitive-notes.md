# Competitive notes

Other open-source projects inspired by Anthropic's
[*Redesigning source control at Anthropic*](https://www.anthropic.com/research/redesigning-source-control).
This file records only how they **present** themselves, to learn presentation technique.
Scion takes no code, design decision or architecture from them, and copies no text or image
from any of them (several are GPL-licensed). None of these names or links belong in the
README.

## 2026-12-18

Repository search answered; per-repository API calls stayed refused, so commits and tags come
from anonymous clones under the scratchpad (subjects only). The 2026-12-15 to 2026-12-17
sections never reached `main` (their PRs wait on the same red CI), so this branch carries them
forward unchanged. Window: since 2026-12-17 06:18 UTC.

| Repository | Stars / forks (12-17 → today) | Last 24 h | Noted |
|---|---|---|---|
| [CarterT27/scion](https://github.com/CarterT27/scion) | 365 / 33 → 367 / 34 | none | Quiet since 2026-10-16; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 184 / 25 | none | Quiet. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | none | `v0.1.0` still the only tag. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 867 → 868 / 93 | none | The fall stopped; last tag `v0.4.2`. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 32 / 2 | none | Last push 2026-12-15. |
| [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 8 / 0 | none | Tags `v0.1.0`, `v0.2.0`, unchanged. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 | none | Last commit 2026-11-05. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | none | Quiet. |
| `stigenai/scion` | 0 / 0 | 5 merged PRs: upload-pack keepalives and HTTP/2 tuning, historical gitlinks stored as opaque entries, multipart upload for large S3 repack writes, a git-commit extension stripped on server-side rebase, a hermetic Bazel build and test target set | Four of five are git-gateway or repack work; no README, benchmark or tag change (latest `v0.1.12`). |
| `graftwood/graftwood` | 0 / 0 | 1 commit: a platform-specific Ctrl-C wait rewritten as part of its clean-room relicensing work | Latest tag `v0.2.10` (2026-12-11). |

Search for repositories created after 2026-10-13 matching "scion" with "source control",
"monorepo", "anthropic" or "redesigning source control" found no new project at ≥ 5 stars
(newcomers since the last run: none above 0 stars).

### What it means for Scion

- **Git gateway hardening** is again where the only feature work went; a git gateway is a Scion
  non-goal, so nothing to propose.
- **Large object-store writes.** One project moved large writes to multipart uploads. Scion
  writes no packs or repack outputs (objects are immutable and individually addressed, and
  large-file chunking is a non-goal), so this does not apply; noted only.
- **Hermetic Bazel build** of a Rust workspace: not on Scion's roadmap and no user need stated;
  noted only.
- Nothing in the window warranted an issue; none opened.

### Our own CI (unchanged)

`main` (`fcac153`) failed again in its 2026-12-17 13:35 UTC run: `cargo-deny` on new RustSEC
advisories (fixes wait in #305) and `fmt + clippy + test` failing; the other jobs passed. The
daily notes PRs from 2026-11-17 on (#311 to #348) still wait on this, and each later branch
carries the earlier unmerged sections forward. Not the Spot-shutdown pattern, so nothing was
rerun.

## 2026-12-17

Repository search answered; per-repository API calls stayed refused, so commits and tags come
from anonymous clones under the scratchpad (subjects only). The 2026-12-15 and 2026-12-16
sections never reached `main` (their PRs wait on the same red CI), so this branch carries them
forward unchanged. Window: since 2026-12-16 06:15 UTC.

| Repository | Stars / forks (12-16 → today) | Last 24 h | Noted |
|---|---|---|---|
| [CarterT27/scion](https://github.com/CarterT27/scion) | 363 / 33 → 365 / 33 | none | Quiet since 2026-10-16. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 183 → 184 / 25 | none | Quiet. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 1 commit: a dependency-bot bump of 21 crates | No feature work; `v0.1.0` still the only tag. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 874 / 93 → 867 / 93 | none | Falling for a third day. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 32 / 2 | none | Recent history (before the window): a one-way git import (12-06) and tenants with quotas plus fair scheduling of background pools (12-11). |
| [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 8 / 0 | none | Tags `v0.1.0`, `v0.2.0`, unchanged. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 | none | Last commit 2026-11-05. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | none | Quiet. |
| `stigenai/scion` | 0 / 0 | 3 merged PRs: batched blob reads and pack-ordered upload-pack, delta-packed bulk pushes with parallel unpack, a repack deadlock fix | All git-gateway performance; no README or benchmark change; latest tag still `v0.1.12` (2026-10-27). |
| `graftwood/graftwood` | 0 / 0 | none | Latest tag `v0.2.10` (2026-12-11). |

Search for repositories created after 2026-10-13 matching "scion" with "source control",
"monorepo", "anthropic" or "redesigning source control" found no new project at ≥ 5 stars.

### What it means for Scion

- **Git gateway performance** is where today's only feature work went; a git gateway is a
  Scion non-goal, so nothing to propose.
- **Tenants and quotas** (seen in one project's history this week) is the direction #315
  (per-principal fair share) already proposes; no new issue.
- Nothing in the window warranted an issue; none opened.

### Our own CI (unchanged)

`main` (`fcac153`) failed again in both runs since the last section (02:39 and 17:35 UTC on
2026-12-16): `cargo-deny` on new RustSEC advisories (fixes wait in #305) and `fmt + clippy +
test` failing. 61 PRs are open, most of them daily notes waiting on this; nothing was rerun
because the failures are not the Spot-shutdown pattern.

## 2026-12-16

Repository search answered; per-repository API calls stayed refused, so commits and tags come
from anonymous clones under the scratchpad (subjects only). The 2026-12-15 section below never
reached `main` (its PR waits on the same red CI), so this branch carries it forward unchanged.
Window: since 2026-12-15 06:17 UTC.

| Repository | Stars / forks (12-15 → today) | Last 24 h | Noted |
|---|---|---|---|
| [CarterT27/scion](https://github.com/CarterT27/scion) | 360 / 32 → 363 / 33 | none | Quiet since 2026-10-16. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 182 → 183 / 25 | none | Quiet. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | none | Last commit 2026-11-29; tag `v0.1.0` (2026-11-01) still the only one. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 882 / 94 → 874 / 93 | none | Falling for a second day. README shows a lands-per-minute table (50 agents, 250 changes, batching on vs off); last tag `v0.4.2`. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 32 / 2 | none | Yesterday's large simplification commit was before the window. |
| [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 7 → 8 / 0 | none | Tags `v0.1.0`, `v0.2.0`, unchanged. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 | none | Last commit 2026-11-05. README: writable workspace mounted in under 50 ms (unprivileged FUSE), an embedded web server with code search and a REST API, local single-file or S3/R2 or Spanner metadata. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | none | Quiet. |
| `stigenai/scion` | 0 / 0 | none on default branch (pushed today) | The project earlier listed as `OpenCSGs/scion` now answers search under this owner (the old name is gone). Tags up to `v0.1.9`; README leads with a demo of four agents landing at once and a median-ms table against git and a peer on a third project's published workloads. |
| `graftwood/graftwood` | 0 / 0 | none (last 2026-12-13) | Apache-2.0 after a series of commits titled "clean-room rewrite" and "relicense"; tags to `v0.2.9`; README chart: import, full clone, one-file commit and one-directory clone against git. |

No repository created after 2026-10-13 newly reached 5 stars; the newest ≥ 5 "scion" hits are
unrelated (device ROMs, a Wine-style layer).

### What it means for Scion

- **Peer benchmarks on shared workloads.** One project measures itself, git and a peer on
  workloads a third project published. That is the shape #345 (a table against the post's
  numbers) and #317 (land saturation row) already ask for; no new issue.
- **Writable virtual workspace and code search in the web UI** (one project's README) map to
  Phase 8 (#295, read-only mount first) and #298 (content search); no new issue.
- Nothing in the window warranted an issue; none opened.

### Our own CI (unchanged)

`main`'s scheduled run at 02:39 UTC today failed the same way: `cargo-deny` on new RustSEC
advisories (fixes wait in #305), four fuzz jobs failing at "Set up job" on one runner, and
`fmt + clippy + test` ending with its `test` and `doc` steps unfinished (no conclusion; the log
is no longer downloadable), so this is not the Spot-shutdown pattern and nothing was rerun.

## 2026-12-15

Repository search answered; per-repository API calls stayed refused, so commits and tags come
from anonymous clones under the scratchpad (subjects only) and features from each README as the
project states it. This is the first section since 2026-10-26: the daily notes PRs from
2026-11-17 on were never merged (see "Our own CI" below), so the gap is filled from today's
reading, not reconstructed. Stars are from the search API.

| Repository | Stars / forks (10-26 → today) | Last commit on default branch | Last 24 h | Noted |
|---|---|---|---|---|
| [CarterT27/scion](https://github.com/CarterT27/scion) | 245 / 19 → 360 / 32 | 2026-10-16 | none | Quiet for two months; stars still rising (+115). No tags. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 119 / 18 → 182 / 25 | 2026-10-14 (pushed 10-27) | none | Quiet; 14 open issues. GPL-3.0: nothing copied. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 3 → 30 / 5 | 2026-11-29 (pushed 12-09) | none | 461 commits since 10-26, tag `v0.1.0`. Hardening: soak-test classifier, Postgres opens its own schema ledger, per-RPC metrics, an xfs CI cell, a doc on land cost growing with directory size. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 988 / 97 → 882 / 94 | pushed 2026-11-22 | none | Stars fell by 106. |
| **new ≥ 5:** [RKKatakam/veil](https://github.com/RKKatakam/veil) | 32 / 2 | 2026-12-15 | 1 commit: "simplify codebase by ~50% and harden across 33 audit rounds" | Rust, Apache-2.0, created 2026-11-03, ~2,000 commits. A jj-style client (change ids, op log, conflicts stored as data) over a central hub. States: server-batched land, land-first/test-after with a `main@tested` ref and server auto-bisect + revert, per-folder ACLs on every read, Linux sandboxes, recorded failed attempts with a reason, signed agent attribution, PRs with approval rules, a passkey web UI. **Benchmark claims:** 207 lands/s on one `main` across a 12-machine cloud cluster, 450k main lands/day on a 20,000-agent YugabyteDB fleet, 3.1× faster clone and 5.4× faster status than git on a 1 GB repo, exactly-once landing when the node holding the land lease is killed (10,473/10,473). Not git-compatible. |
| **new ≥ 5:** [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 7 / 0 | 2026-12-10 | none | Rust (std only), no license file, created 2026-12-05, tags `v0.1.0`, `v0.2.0` (12-09). Server commits, rebases, merges and lands; want-only fetch; any object store; deterministic simulation; checkout-free `write` commands; a git Smart-HTTP read path and a TypeScript bridge SDK; a live hosted instance on an edge platform with a server-rendered UI. **Benchmark claims:** a table that sets each number the reference post reports (merges/day, 2.7 s rebase, 3.7 min agent time per change, CI checkout, >99 % cache hit, 200× less infra, commit cost) beside its own and git's on the same workload; 13,086 lands/s on one hot ref with 1,024 agents on Postgres 16 (96-core bare metal); is_ancestor 12 µs and merge_base 13 µs over 1,000,000 changesets; 10 M files built and queried; a "Where git wins" section. |
| **new ≥ 5:** [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 | 2026-11-05 | none | Apache-2.0, created 2026-11-02. Virtual working directory (FUSE-style), "instant (<30 ms) virtual workspaces", AST merge; cites Piper/CitC as well as the post. |

Other new repositories created after 2026-10-13 that match the searches stayed below 5 stars
(the highest: `utopia-ia/elffuss-braid` 3, `garyships/kudzu` 2, `stigenai/scion` and
`graftwood/graftwood` 0, both pushed today). `baz-scm/gion` (33) and the other ≥ 5 hits of the
broad "scion" search are unrelated (git forge client, device ROMs, games, MCP content).

### What it means for Scion

- **Measured against the post's own numbers.** Two of the three new projects now present
  their benchmark as a row-per-number comparison with what the reference post reports. Scion's
  `docs/ARCHITECTURE.md` "Performance bar" and `docs/BENCHMARKS.md` compare only with git and
  with peers; no table maps the post's numbers to a Scion row. Proposed as today's one issue
  (Phase 10.12 docs step).
- **Land throughput.** Claims of 200 to 13,000 lands/s on one ref make Scion's missing
  saturation row more visible; already proposed in #317 (sustained land throughput) and #306
  (exactly-once with two servers). No new issue.
- **Land-first / test-after and auto-bisect** now stated by two projects; covered by #319 and
  #274.
- **Deep history ancestry** at 10^6 changesets is published by one project; covered by #337.
- **Recorded failed attempts** (keeping why an agent's approach was dropped) is new in the
  field; small and not on the roadmap; noted only.

### Our own CI

Every CI run listed today on `main` and on the notes branches ends `failure`: `cargo-deny`
reports several new RustSEC advisories (it also logs that the `rust-toolchain.toml` musl
toolchain is not installed), and the `fmt + clippy + test` job is marked failed although each of
its steps (fmt, clippy, test, doc) succeeded. Not the Spot-shutdown pattern, so not rerun. The
deps PR #305 and the notes PRs from 2026-11-17 on wait on it.

## Older sections (one line each; full text in git history)

- **2026-10-26:** Three new zero-star projects; two releases with binaries/images and a git gateway (non-goal) seen; weekly table: Scion ahead on web UI + HTTP API + MCP on Postgres + S3, behind on daemon tier, releases and first-try weight (#265).
- **2026-10-25:** API refused, clones only; one project added one-command onboarding, short ids and a stale-base refusal naming the tip; noted, no issue.
- **2026-10-24:** Search found nothing new; one project's git gateway grew; release notes per tag and a pre-1.0 blocker list noted as presentation techniques.
- **2026-10-23:** Nine new repositories in search; demos of many agents landing, a first peer benchmark in a README; a stars drop of more than half on one project; issue opened for following `main` live (#212).
- **2026-10-22:** API refused; graceful shutdown seen as the next operations gap; issue opened (#179).
- **2026-10-21:** API refused; `competitive-stars.csv` started (backfilled); backup/restore and readiness gaps; issue opened (#139).
- **2026-10-19:** New projects marked; light/dark banners, concurrency demos, a link row under badges and unset repository topics noted.
- **2026-10-18:** First reading: star counts from each repository page; unrelated same-name projects excluded.
