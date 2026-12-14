# Competitive notes

Other open-source projects inspired by Anthropic's
[*Redesigning source control at Anthropic*](https://www.anthropic.com/research/redesigning-source-control).
This file records only how they **present** themselves, to learn presentation technique.
Scion takes no code, design decision or architecture from them, and copies no text or image
from any of them (several are GPL-licensed). None of these names or links belong in the
README.

## 2026-12-14

Same method as 2026-12-13: repository search for stars, forks and last push (per-repository API
reads stayed refused), commits and tags from anonymous blobless clones under the scratchpad.
"Last 24 h" means commits after the previous run (2026-12-13 06:21 UTC). This branch is stacked
on the 2026-12-13 notes, which are not on `main` yet. Monday: weekly table below.

| Repository | Stars / forks (12-13 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-14 | 3 commits (PRs #216–#218), no tag (still `v0.2.10`) | **Relicensed under Apache-2.0** (`LICENSE` now Apache-2.0), after re-authoring the last lines its relicensing check counted; then shutdown signal handlers installed on demand. No feature or benchmark change in the README. Only the current tree is Apache-2.0; earlier GPL history still exists, and these notes copy nothing either way. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 356 / 32 → 358 / 32 | 2026-10-16 | none | Quiet; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 181 / 25 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 896 / 94 → 899 / 94 | 2026-11-22 | none | Still at `v0.4.2`. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-12-09 | none on the default branch (last 2026-11-29) | Still at `v0.1.0`; pushes go to work branches. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion), [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion), [stigenai/scion](https://github.com/stigenai/scion), `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git`, `kianaaa19/scionhub` | unchanged (32, 24, 33, 7, 0, 0, 0, 0) | 12-11 … 10-18 | none | Quiet. |

No new repository created after 2026-10-13 reached 5 stars since the last run. Today's
searches surfaced only 0–4-star newcomers already seen, plus one 0-star repository created
2026-12-11 that links the post (`yeisme/lares-open`); not tracked.

### What it means for Scion

- **Licensing.** The most active project is now Apache-2.0 like Scion. That changes nothing in
  how these notes work: still no text, code or design taken from any project.
- **No idea filed today.** Nothing shipped in the window that Scion lacks and has no issue for;
  the open gaps already have issues (#265 dev server, #317 sustained land throughput, #332 git
  export, #334 agent skill, #337 deep-history ancestry, #340 agent provenance).
- **CI is still the blocker.** `cargo-deny` has been red on `main` since 2026-10-27, and on
  2026-12-12 and 12-13 `fmt + clippy + test` on `main` was red as well; no PR has merged since
  2026-10-26, and this branch stacks a nineteenth day of notes. Owner's call.

### Weekly: ahead / behind (2026-12-14)

From each README and docs as stated today; ✓ stated, – absent or stated as not done, ? not
stated. Scion's column is from its own README and `docs/ROADMAP.md` on `main` (unchanged since
2026-10-26). `graft (Y)` is `yuchenZhangTG/graft`, `graft (T)` is
`TheDancingDeveloper-org/graft`. `nanoversion` joins the table this week (7 stars, two
releases, a hosted live instance).

| Feature | Scion | CarterT27 | graftwood | bnsd55 | stigenai | veil | graft (T) | graft (Y) | feder-cr | gion | nanoversion |
|---|---|---|---|---|---|---|---|---|---|---|---|
| CLI | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ jj-style | ✓ | ✓ | ✓ | ✓ | ✓ |
| Server-side land | ✓ | ✓ | ✓ rebase + swap, line merge | ✓ | ✓ | ✓ batched | ✓ (+ revert) | ✓ | ✓ | – client only | ✓ batched |
| Persistent store | ✓ Postgres + S3 | ✓ CockroachDB + S3 | ✓ files + SQLite | ✓ Postgres or SQLite + files | ✓ SQLite or Postgres + S3 | ✓ Postgres/YugabyteDB + S3 | ? | ✓ SQLite + S3 | ✓ | – | ✓ directory, S3, Postgres, log store |
| Derived data | ✓ | ✓ | ✓ | ✓ | ✓ | ? | ? | ? | ✓ | – | ✓ |
| Daemon / cache tier | – (Phase 4) | ✓ | ✓ daemon + cache | ✓ | ✓ | ? | ✓ node | ✓ daemon + FUSE | ✓ | – | ✓ daemon + regional cache |
| Git import | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ? | ✓ | n/a | ✓ |
| Git gateway / export | – (#332) | – | ✓ export | – | ✓ gateway | – no git interop | ✓ export | – | ? | n/a | ✓ Smart-HTTP bridge |
| Auth | ✓ GitHub, SPs, ACLs | ✓ tokens | ✓ scoped tokens | ✓ | ✓ tokens, OIDC, ACLs | ✓ passkeys, folder ACLs | ✓ scoped tokens | ? | ✓ | ✓ forge token | ? |
| Web UI | ✓ | ? | – moved to a hosted service | – | ✓ | ✓ | ? | ✓ | ? | – | ✓ hosted, server-rendered |
| HTTP API | ✓ | ? | ✓ | – | ? | ? | ? | ? | ? | – | ✓ |
| MCP / agent skill | ✓ MCP | ? | ✓ skill (no MCP) | – | ✓ MCP | ? | ✓ MCP | ? | ? | ? | ? |
| Benchmark | ✓ single checkouts | ✓ | ✓ vs git, in-memory + durable | ✓ 50 concurrent | ✓ | ✓ 12-machine cluster | ✓ | claim only | ✓ | ✓ | ✓ row by row against the post's numbers |
| Release | – (Phase 9) | – | ✓ v0.2.10, Apache-2.0 | ✓ v0.1.0 | ✓ v0.1.12 | – | ✓ v0.1.3 | – | ✓ v0.4.2 | ✓ v0.7.0 | ✓ v0.2.0, install script |

**Ahead:** web UI, HTTP API and MCP together, served by the self-hosted server, on Postgres + S3
with GitHub sign-in and directory ACLs. stigenai still matches most of it; graftwood dropped its
bundled web UI this week, and nanoversion's UI is a hosted page.
**Behind:** daemon/cache tier (9 of 10 others), a tagged release (8 of 10), git export or
gateway (4 of 10), and **published scale numbers**: two projects now publish multi-agent land
throughput (one per-node, one across a cluster) and a row-by-row comparison with the post's
figures; Scion's README has a 16-writer row but no saturation figure (#317, #337 open). Change
since 2026-12-07: nanoversion added; graftwood relicensed and moved its web UI out. The blocker
is unchanged: `main` has not moved in seven weeks because CI is red.

## 2026-12-13

Same method as 2026-12-12: repository search for stars, forks and last push (per-repository API
reads stayed refused), commits and tags from an anonymous blobless clone under the scratchpad.
"Last 24 h" means commits after the previous run (2026-12-12 06:21 UTC). This branch is stacked
on the 2026-12-12 notes, which are not on `main` yet. Sunday: no weekly table.

| Repository | Stars / forks (12-12 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-13 | 13 commits (PRs #206–#215), no tag (still `v0.2.10`) | The relicensing plan from yesterday is being carried out: clean-room rewrites of the engine, server and tier code, the CLI and client, the benchmark harness and the documents, one work package per PR. **The bundled web app was deleted** (about 7,400 lines); the README now points to a separate hosted web interface. The README's benchmark section was rewritten with **in-memory and durable bars against git** on synthetic 1,000- and 10,000-file repositories (clone, import, one-file commit, one-directory clone), and it says plainly where git wins (one-file commit, durable, at 10,000 files). `LICENSE` is still GPL-3.0 today: nothing copied. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 355 / 32 → 356 / 32 | 2026-10-16 | none | Quiet; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 180 / 25 → 181 / 25 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 897 / 95 → 896 / 94 | 2026-11-22 | none | Still at `v0.4.2`. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion), [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion), [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion), [stigenai/scion](https://github.com/stigenai/scion), `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git`, `kianaaa19/scionhub` | unchanged | 12-11 … 10-18 | none | Quiet. |

No new repository created after 2026-10-13 reached 5 stars since the last run (the largest
newcomers in today's searches have 4 or fewer, all seen before).

### What it means for Scion

- **The web UI moved out of the open-source repository** in the most active project. Scion's
  web interface is served by the server binary itself (Phase 11); that project's web UI now lives
  only in a hosted service, which the weekly table should note. No idea to file.
- **Benchmarks: in-memory next to durable** is a presentation lesson: showing the
  disk-flushing bar as the one to compare with git, next to the in-memory bar, explains what
  durability costs. Scion's README table already measures only the durable stack (Postgres +
  S3) on a real repository's history, so it is not a like-for-like comparison: synthetic 4 KiB
  files against a real slice. Their import being faster than git while Scion's cold import is
  8.4× slower is the known #168 problem (one object-store request per blob); not filed again.
- **CI is still the blocker.** `cargo-deny` has been red on `main` since 2026-10-27 (the
  2026-12-12 notes PR failed only on it, every other job green), #305 is red too, and no PR has
  merged since 2026-10-26; this branch stacks an eighteenth day of notes. Owner's call.

## 2026-12-12

Same method as 2026-12-11: repository search for stars, forks and last push (per-repository API
reads stayed refused), commits and tags from anonymous blobless clones under the scratchpad.
"Last 24 h" means commits after the previous run (2026-12-11 06:22 UTC). This branch is stacked
on the 2026-12-11 notes, which are not on `main` yet. Saturday: no weekly table.

| Repository | Stars / forks (12-11 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-12 | 11 commits (PRs #193–#204), **tag `v0.2.10`** | Release 0.2.10 is **access control**: a server given a tokens file requires scoped, expiring tokens; the client sends them, the daemon forwards them and the cache holds an upstream token. Then a client token is matched to a remote by **path prefix** (host-wide or per repository, longest wins), a server is identified by host *and* path, an architecture review was added to its roadmap, and four decision records for **a hosted offering** (license, addressing, tokens, secrets). One record decides **Apache-2.0 for the whole project** by clean-room replacement of a second contributor's files; the first such replacement (the protocol crate) landed. Still GPL-3.0 today: nothing copied. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 353 / 32 → 355 / 32 | 2026-10-16 | none | Quiet; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 178 / 25 → 180 / 25 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 947 / 95 → 897 / 95 | 2026-11-22 | none | Still at `v0.4.2`. Search reports 50 fewer stars than yesterday; recorded as read. |
| [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 6 / 0 → 7 / 0 | 2026-12-10 | none | Still at `v0.2.0`. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 32 / 2 | 2026-12-11 | none on the default branch | Push before the window. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion), [stigenai/scion](https://github.com/stigenai/scion), `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git`, `kianaaa19/scionhub` | unchanged | 12-10 … 10-18 | none on the default branch | Quiet. |

No new repository created after 2026-10-13 reached 5 stars since the last run; the newcomers in
today's searches (`13Mai13/agent-vcs`, `krisyotam/scion`, `gitdeeper15/Scion`) have 0 stars.

### What it means for Scion

- **Access control** is no longer an area where Scion is ahead alone: graftwood now has scoped,
  expiring tokens through every tier. Scion's Phase 7 (stateless signed tokens, per-repository
  grants with directory scope, GitHub sign-in) still goes further; no new idea.
- **Tokens by path prefix** solve a problem Scion does not have: a Scion token names a principal
  and grants are per repository on the server, so one token per server is enough. Not filed.
- **A hosted offering is being designed in writing** (decision records before code). Scion's
  Phase 9.9 covers the hosted instance; nothing to add.
- **Licensing may change.** If graftwood finishes its move to Apache-2.0, the GPL reason for not
  copying goes away for it, but these notes still take no text, code or design from any project.
- **CI is still the blocker.** `cargo-deny` has been red on `main` since 2026-10-27, #305 is red
  too, and no PR has merged since 2026-10-26; this branch stacks a seventeenth day of notes.
  Owner's call.

## 2026-12-11

Same method as 2026-12-10: repository search for stars, forks and last push (per-repository API
reads stayed refused), commits and tags from anonymous blobless clones under the scratchpad.
"Last 24 h" means commits after the previous run (2026-12-10 04:40 UTC). This branch is stacked
on the 2026-12-10 notes, which are not on `main` yet. Friday: no weekly table.

| Repository | Stars / forks (12-10 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-11 | 50 commits (PRs #143–#192), **tags `v0.2.4` … `v0.2.9`** | Six releases in a day, one roadmap phase each: paged `ListRefs` with a deterministic simulation of concurrent writers and a bytes-per-commit measurement against git; `restore`; `--json` on every command; batched chain creation that speeds up git import, and import that continues from an earlier export; Homebrew and Arch recipes rendered from a release's checksums; **agent context on commits** (model, session, task as opt-in `agent.*` metadata keys); **blame**; **line-level text merge** at rebase and land. GPL-3.0: nothing copied. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 32 / 2 | 2026-12-11 | 1 commit | Sharded caches, fair scheduling of background and object-store pools, and **tenants with quotas**. |
| [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 6 / 0 | 2026-12-10 | 1 commit | Its HTTP layer now has no crates.io dependencies at all (own TLS stack). |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-12-10 | 1 commit (tags up to `v0.1.3`) | Mirror credential fix. AGPL-3.0: nothing copied. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 350 / 30 → 353 / 32 | 2026-10-16 | none | Quiet; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 176 / 25 → 178 / 25 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 946 / 95 → 947 / 95 | 2026-11-22 | none | Still at `v0.4.2`. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion), [stigenai/scion](https://github.com/stigenai/scion), `yumaitau/yuma-agent-git`, `kianaaa19/scionhub` | unchanged | 12-10 … 10-18 | none on the default branch | Quiet. |

No new repository created after 2026-10-13 reached 5 stars since the last run.

### What it means for Scion

- **Agent provenance on commits** is the one thing shipped today that Scion has no step for:
  Phase 11.5 gives agents `--json` but records nothing about which agent wrote a changeset.
  `Changeset.extra` already holds provenance and is printed by `scn log --json`, so it needs no
  new field (invariant 4). Filed as #340.
- **Blame, `--json` on every command, restore and paged ref listing** are things Scion already
  has (Phases 2, 11.5, 9); the gap on those closed in the other direction.
- **Line-level text merge** at land is #292's territory (measure first); no new idea.
- **Distribution recipes** (Homebrew, Arch) belong to Phase 9 with #281; not filed.
- **Tenants and quotas** are near #315 (per-principal fair share); no new idea.
- **CI is still the blocker.** `cargo-deny` is red on `main` (zstd advisories
  RUSTSEC-2026-0391, -0398, -0403 among others on the 2026-12-10 run), #305 is red too, and
  no PR has merged since 2026-10-26; this branch stacks a sixteenth day of notes. Owner's call.

## 2026-12-10

Same method as 2026-12-09: repository search for stars, forks and last push, commits and tags
from anonymous blobless clones under the scratchpad. "Last 24 h" means commits after the
previous run (2026-12-09 06:20 UTC). This branch is stacked on the 2026-12-09 notes, which are
not on `main` yet. Thursday: no weekly table.

| Repository | Stars / forks (12-09 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 6 / 0 | 2026-12-10 | 5 commits, **tag `v0.2.0`** | A named CLI, a deep-history blame fix, a git Smart-HTTP bridge so plain `git clone` works against it, and a CI-side bridge to one hosted forge. Its release commit lists what the release does in one line each. |
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-10 | 2 PRs (#141, #142) | A written record of the `v0.2.3` release, and a spec for its next phase titled after a scale-hardening write-up by another company. GPL-3.0: nothing copied. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 346 / 30 → 350 / 30 | 2026-10-16 | none | Quiet; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 174 / 25 → 176 / 25 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 943 / 95 → 946 / 95 | 2026-11-22 | none | Still at `v0.4.2`. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion), [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion), [stigenai/scion](https://github.com/stigenai/scion), `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git`, `kianaaa19/scionhub` | unchanged | 12-09 … 10-18 | none on the default branch | Quiet. |

New repositories created after 2026-12-05 that name the post or call themselves Scion-style
version control: `AgenticCore/Scion-orchard` (0 stars, created 2026-12-07), a Node.js framework
that bundles git-compatible version control with notes and a knowledge graph; not a
reimplementation of the post's design, not tracked.

### What it means for Scion

- **Release notes as one line per capability** (nanoversion's `v0.2.0`) is the same lesson as
  the 2026-12-08 release retrospective: worth adopting for Scion's first tagged release. No new
  idea filed.
- **CI is still the blocker.** `cargo-deny` has been red since 2026-10-27, #305 is red too, and
  no PR has merged since 2026-10-26; this branch stacks a fifteenth day of notes. The
  remaining advisories need a `deny.toml` or dependency decision (#300). Owner's call.

## 2026-12-09

Same method as 2026-12-08: repository search for stars, forks and last push (per-repository API
reads stayed refused), commits and tags from anonymous blobless clones under the scratchpad.
"Last 24 h" means commits after the previous run (2026-12-08 06:20 UTC). This branch is stacked
on the 2026-12-08 notes, which are not on `main` yet. Wednesday: no weekly table.

| Repository | Stars / forks (12-08 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-09 | 10 PRs (#131–#140), **tag `v0.2.3`** | A whole roadmap phase in one night: **a regional cache tier** that daemons read objects through, the server reachable over https with certificate checks, Unix-socket listeners that refuse remote clients by default, load shedding with an explicit "nothing processed" reply, a recorded upstream at clone, and paths that leave the working copy refused in every checkout. GPL-3.0: nothing copied. |
| **new:** [nanocodexyz/nanoversion](https://github.com/nanocodexyz/nanoversion) | 6 / 0 | 2026-12-08 | ~15 perf commits (256 since 2026-12-05), tag `v0.1.0` | Rust, std only, no license file yet. Server-side commit, rebase and land; any object store (directory, S3, Postgres). README leads with a **"Against the bar"** table: each number the post reports, next to its own measurement and git's on the same workload, then a **"Where git wins"** list. Claims include thousands of lands/s on one hot ref, `is_ancestor` / merge-base in microseconds over **1,000,000 changesets on 10,000,000 files**, store reads per change at three history depths, a per-tier cache hit rate, and a live edge deployment with a server-rendered UI. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 31 / 2 → 32 / 2 | 2026-12-06 | none | README states 207 landings/s on a cluster of up to 12 machines (2026-11-20/21). |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 172 / 24 → 174 / 25 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [CarterT27/scion](https://github.com/CarterT27/scion), [feder-cr/git-ai](https://github.com/feder-cr/git-ai), [bnsd55/openscion](https://github.com/bnsd55/openscion), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 346 / 30, 943 / 95, 30 / 5, 24 / 0, 33 / 4 (unchanged) | 10-16, 11-22, 12-03, 11-05, 11-16 | none | Quiet. |
| [stigenai/scion](https://github.com/stigenai/scion), `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git`, `kianaaa19/scionhub` | 0 / 0 | 12-08, 12-04, 12-05, 10-18 | none | Quiet. |

New repositories created after 2026-10-13 with 5 or more stars: `nanocodexyz/nanoversion`
(above). The `Scion-Project/*` repositories that the search returns (10, 8, 4 stars) are a
phone-OS project with the same word in its name, not source control; not tracked.

### What it means for Scion

- **A table against the post's own numbers** is the strongest presentation in the field now:
  one row per number the post reports, the project's measurement beside it, git's beside that,
  and a separate list of where git still wins. Scion's `docs/BENCHMARKS.md` compares with git
  row by row but not with the post's bar; worth adopting when Phase 10.12 writes the
  "Performance bar" section. Not filed (one idea per run).
- **Deep-history ancestry is measured elsewhere, not here.** Invariant 1 is Scion's core claim,
  yet nothing measures ancestry beyond the bench-real slice. Filed as #337: one ignored test
  that times `is_ancestor` and merge-base and counts store reads at 10^3 to 10^6 changesets on
  the memory stores, asserting the reads grow at most logarithmically.
- **The daemon/cache tier gap widened**: graftwood now ships a regional cache between daemons
  and the server, as the reference design has. Scion's Phase 4 covers it; no new idea.
- **CI is still the blocker.** `cargo-deny` has been red on `main` since 2026-10-27
  (RUSTSEC-2026-0391, -0398, -0403, -0410, -0414, -0433, -0457 on the 2026-12-08 run), #305
  is red too, and no notes PR has merged since 2026-10-26; this branch stacks a fourteenth day.
  Owner's call.

## 2026-12-08

Same method as 2026-12-07: repository search for stars, forks and last push, commits and tags
from an anonymous blobless clone under the scratchpad. "Last 24 h" means commits dated
2026-12-07 06:00 UTC or later. This branch is stacked on the 2026-12-07 notes, which are not on
`main` yet. Tuesday: no weekly table.

| Repository | Stars / forks (12-07 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 942 / 95 → 943 / 95 | 2026-11-22 | none | Still at `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 342 / 30 → 346 / 30 | 2026-10-16 | none | Quiet; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 171 / 24 → 172 / 24 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-07 | 5 PRs (#101, #121–#124), no new tag | Specs, not code: a written **release retrospective** for `v0.2.2` kept in the repository ("what it showed"), a drafted hosting spec (identity, protected refs, events) and a network-tiers spec. GPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-12-08 | none on the default branch | Push to another branch; still `v0.1.12`. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion), [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion), `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git`, `kianaaa19/scionhub` | unchanged | 12-06 … 10-18 | none | Quiet. |

New repositories created after 2026-12-01 that name the post: none beyond those listed.

### What it means for Scion

- **A release retrospective as a document** is a presentation technique worth keeping in
  mind for Scion's first tagged release (Phase 9): what the release measured and what it
  showed, linked from the changelog. Nothing to do before a release exists.
- **CI is still the blocker**, unchanged since 2026-10-27: `cargo-deny` advisories fail on
  `main` and on every PR, so no notes PR has merged since 2026-10-26 and this branch stacks a
  thirteenth day. Owner's call (#305 or a `deny.toml` decision).

### 2026-12-08, second run (06:20 UTC)

Same method, window since the first run (04:40 UTC). Stars and forks are unchanged for every
tracked repository; `competitive-stars.csv` gets no new rows. No new tag anywhere.

- [graftwood/graftwood](https://github.com/graftwood/graftwood): three PRs (#125–#127): the
  hosting spec adds sign-in with an SSH key, two dependencies move past an advisory and a yank,
  and publishing to crates.io leaves the release workflow. GPL-3.0: nothing copied.
- [stigenai/scion](https://github.com/stigenai/scion): three merged PRs (#27, #37, #39):
  configuration paths made absolute, lifecycle work, and bounded waits. Still `v0.1.12`.
- Everyone else: quiet. No new repository naming the post since the first run.

**For Scion:** nothing new to file. The other project clearing an advisory the same day it
appeared is the contrast worth noting: Scion's `cargo-deny` has been red since 2026-10-27.

## 2026-12-07

Same method as 2026-12-06: repository search for stars, forks and last push (per-repository API
reads stayed refused), commits and tags from an anonymous blobless clone under the scratchpad.
"Last 24 h" means commits dated 2026-12-06 06:00 UTC or later. This branch is stacked on the
2026-12-06 notes, which are not on `main` yet. Monday: weekly table below.

| Repository | Stars / forks (12-06 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 942 / 95 | 2026-11-22 | none | Still at `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 335 / 29 → 342 / 30 | 2026-10-16 | none | Quiet; stars still rising. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 171 / 24 | 2026-10-27 | none | Superseded by `graftwood/graftwood`. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-12-03 | none | Still at `v0.1.0`. |
| `kianaaa19/scionhub` | 0 / 0 | 2026-10-18 | none | Dormant. |
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-07 | 22 commits (#97–#119), **tag `v0.2.2`** | First release, with two more roadmap phases closed. **Packages**: a reproducible release tarball, `.deb` and `.rpm` with systemd units, a macOS disk image with launchd plists, third-party license notices in every package, a check that installs a package on a clean system, build attestations, a static-vs-glibc benchmark at release time, and `docs/install.md` (Debian, Fedora, tarball, macOS, WSL, running as a service); the client also on crates.io. **An agent skill**: a `SKILL.md` that teaches a coding agent the CLI's working loop, a command reference and a recovery guide whose every recovery is performed in tests, the commands' output pinned by tests, `gw skill print` / `gw skill install` (writes the skill into the project's agent-skills directory from the binary, no Node needed), a CI check on the skill's layout, and an evaluation harness of agent tasks with check scripts. Also: a checkout whose paths collide on a case-insensitive filesystem is refused. README still states import is about four times slower than git. GPL-3.0: nothing copied. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 31 / 2 | 2026-12-06 | none | The 2026-12-06 push (git import command) was already noted. |
| `yumaitau/yuma-agent-git`, `TheDancingDeveloper-org/graft`, [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 12-05, 12-04, 12-03 | none | Quiet. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 24 / 0, 33 / 4 | 11-05, 11-16 | none | Quiet. |

New repositories created after 2026-10-13 with 5 or more stars: none beyond those listed.

### What it means for Scion

- **An agent skill is the row we have no plan for.** Scion serves agents through `scion-mcp`
  and `scn --json` (Phase 11), but nothing tells an agent *how to work* with `scn`: the loop
  (clone a directory, edit, commit, land, what to do on a refused land or a conflict). The
  other project now ships that as a skill file the binary can install, with every recovery it
  describes exercised in tests. A skill costs an agent no server and no token, which MCP does.
  Filed as #334: one PR that adds a skill file for `scn` and a test that every
  command it names exists (no new crate, RPC or table).
- **Packaging**: the other project now releases `.deb`, `.rpm` and a macOS image; Scion's
  Phase 9 plans tarballs, an install script and a server image, and #281 already asks for
  provenance attestations. Native packages are not on the roadmap; noted, no issue (the
  roadmap does not call for them).
- **Case-colliding paths refused at checkout**: worth checking in `scn` once CI runs again;
  not filed (one idea per run).
- **CI is still the blocker.** #333's run finished on 2026-12-06 with `cargo-deny` red
  (RUSTSEC-2026-0391, -0398, -0403, -0410, -0414 among others: zstd, pulldown-cmark and a wasm
  allocator) and `fmt + clippy + test` red; the job log also shows the pinned musl toolchain
  "not installed" on the runner. #305 (the dependency bump) is red too. No notes PR has merged
  since 2026-10-26 and this branch stacks a twelfth day; the earlier unstacked notes PRs
  (#273–#316) each still carry their own day's section. Owner's call.

### Weekly: ahead / behind (2026-12-07)

From each README and docs as stated today; ✓ stated, – absent or stated as not done, ? not
stated. Scion's column is from its own README and `docs/ROADMAP.md` on `main` (unchanged since
2026-10-26). `graftwood` replaces `tinyhumansai`, which it renamed. `graft (Y)` is
`yuchenZhangTG/graft`, `graft (T)` is `TheDancingDeveloper-org/graft`.

| Feature | Scion | CarterT27 | graftwood | bnsd55 | stigenai | veil | graft (T) | graft (Y) | feder-cr | gion |
|---|---|---|---|---|---|---|---|---|---|---|
| CLI | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ jj-style | ✓ | ✓ | ✓ | ✓ |
| Server-side land | ✓ | ✓ | ✓ rebase + swap | ✓ | ✓ | ✓ batched | ✓ (+ revert) | ✓ | ✓ | – client only |
| Persistent store | ✓ Postgres + S3 | ✓ CockroachDB + S3 | ✓ files + SQLite | ✓ Postgres or SQLite + files | ✓ SQLite or Postgres + S3 | ✓ Postgres + S3 | ? | ✓ SQLite + S3 | ✓ | – |
| Derived data | ✓ | ✓ | ✓ | ✓ | ✓ | ? | ? | ? | ✓ | – |
| Daemon / cache tier | – (Phase 4) | ✓ | ✓ daemon + cache, fs watcher | ✓ | ✓ | ? | ✓ node | ✓ daemon + FUSE | ✓ | – |
| Git import | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ (new) | ✓ | ? | ✓ | n/a |
| Git gateway / export | – (#332) | – | ✓ export | – | ✓ gateway | – | ✓ export | – | ? | n/a |
| Auth | ✓ GitHub, SPs, ACLs | ✓ tokens | ✓ access control | ✓ | ✓ tokens, OIDC, ACLs | ✓ passkeys | ✓ scoped tokens | ? | ✓ | ✓ forge token |
| Web UI | ✓ | ? | ✓ | – | ✓ | ✓ | ? | ✓ | ? | – |
| HTTP API | ✓ | ? | ✓ | – | ? | ? | ? | ? | ? | – |
| MCP / agent skill | ✓ MCP | ? | ✓ skill (no MCP) | – | ✓ MCP | ? | ✓ MCP | ? | ? | ? |
| Benchmark | ✓ single checkouts | ✓ | ✓ vs git, chart | ✓ 50 concurrent | ✓ | ✓ | ✓ | claim only | ✓ | ✓ |
| Release | – (Phase 9) | – | ✓ v0.2.2, deb/rpm/dmg | ✓ v0.1.0 | ✓ v0.1.12 | – | ✓ v0.1.3 | – | ✓ v0.4.2 | ✓ v0.7.0 |

**Ahead:** web UI, HTTP API and MCP together on Postgres + S3 with GitHub sign-in and directory
ACLs; graftwood now matches web UI and HTTP API (on SQLite) and stigenai matches most of it.
**Behind:** daemon/cache tier (8 of 9 others), a tagged release (7 of 9; one now ships native
packages), git export (3 of 9), an agent skill (1). Change since 2026-11-30: graftwood went from
none of daemon, export, release and skill to all four in one week. The blocker is the same as
last week: `main` has not moved in six weeks because CI is red.

## 2026-12-06

Same method as 2026-12-05: repository search for stars, forks and last push (per-repository API
reads stayed refused), commits and tags from anonymous shallow or blobless clones under the
scratchpad. "Last 24 h" means commits dated 2026-12-05 06:00 UTC or later. This branch is
stacked on the 2026-12-05 notes, which are not on `main` yet. Sunday: no weekly table.

| Repository | Stars / forks (12-05 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 939 / 95 → 942 / 95 | 2026-11-22 | none | Still at `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 332 / 29 → 335 / 29 | 2026-10-16 | none | Quiet. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 171 / 24 | 2026-10-27 | none | Superseded by `graftwood/graftwood` (below). |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-12-03 | none | Last commit 2026-11-29 (soak classifier); about 380 commits since 2026-10-26, nearly all tests, runbooks and CI hygiene. Only tag still `v0.1.0` (2026-11-01). |
| `kianaaa19/scionhub` | 0 / 0 | 2026-10-18 | none | Dormant. |
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-06 | ~33 PRs (#61–#96), no tag | Three of its roadmap phases closed in one day. **Daemon**: a node store that fetches each object from the server once, bounded in two generations, snapshots to boot a daemon from a file; status and commit benchmarked through it. **Git import**: a branch's first-parent history into a ref, resumable, with an author map, reading git through the git binary. **Git export**: a ref's history written as git history through `git fast-import`, the id map kept in **git notes**, an export that continues where the last one stopped, benchmarked. Hardening: a daemon socket trusted only in a user-owned directory, checkouts never written outside the working copy, bounded object fetches. GPL-3.0: nothing copied. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 31 / 2 | 2026-12-06 | 1 | One-way git → project import command. Tag `pre-git-removal` only. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-12-05 | 1 | CI timeout raise only. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-12-04 | none | Since 2026-11-21 (not covered day by day here): tags `v0.1.2` and `v0.1.3`; a server-side **revert of a land in one call**; a content **search RPC** with a CLI `grep` and an MCP tool; `status --upstream` naming the lands that touched your paths since your base; the token denylist checked on reads too. AGPL-3.0: nothing copied. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion), [stigenai/scion](https://github.com/stigenai/scion) | 24 / 0, 33 / 4, 0 / 0 | 11-05, 11-16, 12-03 | none | Quiet. |

New repositories created after 2026-10-13 with 5 or more stars: none beyond those listed (two
`Scion-Project/*` hits are Android device kernels, unrelated).

### What it means for Scion

- **Git export is the row where we are now behind with no plan.** Scion imports git (Phase 6)
  but the FAQ says "There is no export back to git", and two public implementations now have a
  way back (one a git gateway, one a fast-import export with the id map in git notes). An
  export is the exit path a team asks about before trying a new VCS, and it lets existing git
  CI keep running against `main`. Filed as #332: an operator command that
  writes a ref's first-parent changesets as git history, keeping the id map on the git side so
  no table or changeset field is added (invariants 4 and 7 untouched).
- **Server-side revert and content search**: both already ours on paper — Phase 5.10 (revert)
  and #298 (search, MCP first). No new issue.
- **"Lands that touched my paths since my base"**: close to #212 (`scn watch`) and #278
  (`land --dry-run`); not filed separately.
- **Daemon tier**: the other project now has a working daemon with snapshot boot; ours is
  Phase 4, planned. No issue (reordering phases is not a one-PR step).
- **CI is still the blocker.** #331's run has been "Queued" since 2026-12-05 06:22 UTC and
  `main`'s scheduled run since 2026-12-05 15:56 UTC; the last job a runner finished was on
  2026-12-01/02. The daily notes PRs since 2026-11-08 are stacked and unmerged. Owner's call.

## 2026-12-05

Same method as 2026-12-04 for stars, forks and last push (repository search). Per-repository
API reads were refused to this session today, so commit and tag counts come only from the
one new repository's anonymous shallow clone. This branch is stacked on the 2026-12-04 notes,
which are not on `main` yet.

| Repository | Stars / forks (12-04 → today) | Last push | Noted |
|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 936 / 95 → 938 / 95 | 2026-11-22 | Quiet. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 331 / 29 → 332 / 29 | 2026-10-16 | Quiet. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 171 / 24 | 2026-10-27 | Quiet. GPL-3.0: nothing copied. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-12-03 | Quiet since the last run. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 30 / 2 → 31 / 2 | 2026-11-24 | Quiet. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 24 / 0, 33 / 4 (unchanged) | 11-05, 11-16 | Quiet. |
| `TheDancingDeveloper-org/graft`, [stigenai/scion](https://github.com/stigenai/scion), `kianaaa19/scionhub`, `yumaitau/yuma-agent-git` | 0 / 0 | 12-04, 12-03, 10-18, 11-27 | No change in stars. |
| **new:** [graftwood/graftwood](https://github.com/graftwood/graftwood) | 0 / 0 | 2026-12-04 | Rust, GPL-3.0 (nothing copied), created 2026-12-03, about 50 PRs in two days. First screen: a full-width social image, the name, a bold four-word tagline with a project domain, a two-sentence description with the inspiration link, then **Benchmarks** directly: one SVG bar chart against git (import, full clone, one-file commit, one-directory clone at 1,000 and 10,000 files), two bars for the tool (in memory and durable), and a paragraph that states where it is slower than git and why. The chart generator is committed; methodology and raw numbers live in `benchmarks/README.md`. "Why" comes after the chart. |

No other repository created after 2026-11-25 matching the searches.

### What it means for Scion

- **Presentation lesson: state the losing number next to the winning ones.** The newcomer's
  chart paragraph says plainly where it is slower than git and gives the reason. Scion's
  benchmark section is already generated from `docs/bench-real.csv`; a one-line "where Scion
  is slower, and why" under that chart would follow the same honesty without copying anything.
  Candidate for a README PR once CI runs again; not done today.
- **Still blocking: our CI.** No runner has picked up a job since 2026-12-02 03:35 UTC. The
  2026-12-04 PR run (#330) and the 2026-12-04 scheduled `main` run are still "Queued" after more
  than 24 hours. `cargo-deny` on `main` stays red until #305 merges. This branch stacks a tenth
  day. Owner's call.

### 2026-12-05, second run (06:30 UTC)

Repository search answered; per-repository API reads stayed refused, so commits and tags come
from anonymous shallow clones under the scratchpad. Window: since the first run (01:40 UTC).
Stars unchanged except `feder-cr/git-ai` (938 → 939); the CSV's row for today is updated and
Scion's own row, missing from the first run, is added.

| Repository | Since the first run | Noted |
|---|---|---|
| [graftwood/graftwood](https://github.com/graftwood/graftwood) | 9 PRs (#52–#60), no tag | **Successor of [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion)**: its second commit renames that project, and the description is the same; the old repository has not moved since 2026-10-27. Since the first run it planned and started its daemon phase: a client protocol bump, `status` and `update` commands (update refuses before writing when local edits collide), a **node daemon** that is a bounded proxy on a private Unix socket which the CLI uses when present, and a **change journal** in the daemon that watches working copies so status and commit cost what changed instead of a tree walk. It also drafted specs for git ingestion and **git export** as a separate delivery phase. Earlier in the 24 h window: a segment object store (a batch of objects written as one frame and flushed once) made the default, which took its durable import from about four times slower than git to faster than git; a concurrent-commits benchmark scenario; a Linux workstation run. GPL-3.0: nothing copied. |
| All other tracked repositories | none | Quiet. |

No new repository created after 2026-10-13 with 5 or more stars beyond those already listed.

#### What it means for Scion

- **A packed object store answered the same slow row we have.** Scion's cold import is 8.4×
  git because each blob is one object-store `PUT` (`docs/BENCHMARKS.md`); #168 already asks the
  owner to decide how blob presence and storage change, so no new issue. The data point for
  that decision: writing a batch as one append-only object moved the other project's durable
  import past git. Packing keeps invariant 9 (append-only) but changes the object layout the
  architecture describes, so it stays the owner's call.
- **Daemon and file watcher**: Scion's Phase 4 is planned and deliberately waits for more than
  one machine to serve; the other project is now ahead on this row. No issue: an idea that
  reorders the roadmap is not a one-PR step.
- **Concurrent-commits benchmark**: covered by the open #317 and #325.
- **CI still blocked**: #331's jobs have been "Queued" since 01:40 UTC, #330's since
  2026-12-04 06:20 UTC, `main`'s scheduled run since 2026-12-04 15:21 UTC.

## 2026-12-04

Same method as 2026-12-03 (repository search for stars, forks and last push; commits and tags
from anonymous shallow clones under the scratchpad). "Last 24 h" means commits dated
2026-12-03 06:00 UTC or later. This branch is stacked on the 2026-12-03 notes, which are not on
`main` yet.

| Repository | Stars / forks (12-03 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 935 / 95 → 936 / 95 | 2026-11-22 | none | Still at `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 328 / 29 → 331 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 169 / 24 → 171 / 24 | 2026-10-27 | none | Quiet; no tag. GPL-3.0: nothing copied. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-12-03 | none | Last push (03:01 UTC) predates the window. Still at `v0.1.0`. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 30 / 2, 24 / 0, 33 / 4 (unchanged) | 11-24, 11-05, 11-16 | none | Quiet. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-12-04 | 1 commit | Token scopes: a wildcard "land on any line" grant for operator, oversight and service tokens. Still at `v0.1.3`. AGPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-12-03 | none | Last push predates the window. Still at `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-11-27 | none | Quiet. |

New repositories created after 2026-10-13 matching the searches with 5 or more stars: none
beyond those already listed.

### What it means for Scion

- **Nothing to act on**: one small permission change in one project (a wildcard land grant for
  service tokens). Scion's ACLs are per repository and server refs are only `main` and
  `release/*`, so a per-line wildcard has no counterpart to add; no issue this run.
- **Still blocking: our CI.** No runner has picked up a job since 2026-12-02 03:35 UTC: #328's
  and #329's runs were cancelled after 24 hours in the queue, and the 2026-12-03 scheduled
  `main` run is still queued. `cargo-deny` on `main` stays red until #305 merges. This branch
  stacks a ninth day. Owner's call.

## 2026-12-03

Same method as 2026-12-02 (repository search for stars, forks and last push; commits and tags
from anonymous shallow clones under the scratchpad). "Last 24 h" means commits dated
2026-12-02 06:00 UTC or later. This branch is stacked on the 2026-12-02 notes, which are not on
`main` yet.

| Repository | Stars / forks (12-02 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 933 / 94 → 935 / 95 | 2026-11-22 | none | Still at `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 327 / 29 → 328 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 169 / 24 | 2026-10-27 | none | Quiet; no tag. GPL-3.0: nothing copied. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-12-03 | none on `main` | The push went to side branches; `main` last moved 2026-11-29. Still at `v0.1.0`. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 30 / 2, 24 / 0, 33 / 4 (unchanged) | 11-24, 11-05, 11-16 | none | Quiet. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-11-30 | none | Still at `v0.1.3`. AGPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-12-03 | none on `main` | The push went to side branches; `main` last moved 2026-11-27. Still at `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-11-27 | none | Quiet. |

New repositories created after 2026-11-20 matching the searches: none.

### What it means for Scion

- **Another quiet day**: no commit on a default branch, no release and no README change in any
  listed project, so no new presentation idea this run.
- **Still blocking: our CI.** `main` has failed `cargo-deny` since 2026-11-25 (six advisories
  in the zstd and pulldown-cmark crates; the open deps PR #305 takes the fixed releases), and
  since 2026-12-02 03:35 UTC no job has been picked up by a runner: the 2026-12-02 scheduled
  `main` run was cancelled after 24 hours in the queue, and #328's run is still queued. This
  branch stacks an eighth day. Owner's call.

## 2026-12-02

Same method as 2026-12-01 (repository search for stars, forks and last push; per-repository API
calls are still refused, so commits and tags come from anonymous shallow clones under the
scratchpad). "Last 24 h" means commits dated 2026-12-01 06:00 UTC or later. This branch is
stacked on the 2026-12-01 notes, which are not on `main` yet.

| Repository | Stars / forks (12-01 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 930 / 94 → 933 / 94 | 2026-11-22 | none | Still at `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 327 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 168 / 24 → 169 / 24 | 2026-10-27 | none | Quiet; no tag. GPL-3.0: nothing copied. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-11-29 | none | Still at `v0.1.0`. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 30 / 2, 24 / 0, 32 / 4 → 33 / 4 | 11-24, 11-05, 11-16 | none | Quiet. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-11-30 | none | Still at `v0.1.3`. AGPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-11-29 | none | Still at `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-11-27 | none | Quiet. |

New repositories created after 2026-10-13 matching the searches: none reached 5 stars beyond
those already listed (the 8- and 10-star `scion` hits are still phone device trees; a 3-star
agent-landing project inspired by the post stays below the bar).

### What it means for Scion

- **A quiet day across the field**: no commit, release or README change in any listed project
  in the last 24 hours, so no new idea and no issue this run.
- **Still blocking: our CI.** No notes PR has merged since 2026-10-26 (`cargo-deny` failed on
  `main` on 2026-11-29 and 2026-11-30), and today's scheduled `main` run (03:35 UTC) was still
  queued with every job waiting for a runner when this was written. This branch stacks a
  seventh day. Owner's call.

## 2026-12-01

Same method as 2026-11-30 (repository search for stars, forks and last push; per-repository API
calls are still refused, so commits and tags come from anonymous shallow clones under the
scratchpad). "Last 24 h" means commits dated 2026-11-30 06:00 UTC or later. This branch is
stacked on the 2026-11-30 notes, which are not on `main` yet.

| Repository | Stars / forks (11-30 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 929 / 94 → 930 / 94 | 2026-11-22 | none | Latest tag `v0.4.2` (2026-11-05). |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 326 / 29 → 327 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 168 / 24 | 2026-10-27 | none | Quiet; no tag. GPL-3.0: nothing copied. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-11-29 | none | Still at `v0.1.0`. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 30 / 2, 24 / 0, 32 / 4 (unchanged) | 11-24, 11-05, 11-16 | none | Quiet. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-11-30 | 10 commits, **tag `v0.1.3`** | Release 0.1.3 adds **server-side content search**: a Search RPC scanned on the server (walk bounded by entries visited, oversized blobs skipped from the frame header), a `grep` CLI command, a JSON API route and an MCP search tool. Also: revoked tokens are now refused on reads as well as writes. AGPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-11-29 | none | Still at `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-11-27 | none | Quiet. |

New repositories created after 2026-10-13 matching the searches: none reached 5 stars beyond
those already listed (projects of 12–30 stars about agent version control turned up again, but
their READMEs do not mention Scion or the post, so they stay out).

### What it means for Scion

- **Content search on the server is now shipped by a second project** (after the one that has
  it in its MCP tools). Scion already has the idea filed as #298 (search file contents at a
  changeset, MCP tool first, Phase 11 area), so no new issue; the released shape above (one
  server-side scan, a bound on entries visited, a CLI command, an API route and an MCP tool from
  the same RPC) is the one #298 describes, which supports doing it as one PR.
- **Still blocking: our CI.** `cargo-deny` still fails on `main` (run of 2026-11-30 19:44 UTC:
  RUSTSEC-2026-0391, -0398, -0403 among the advisories; #305 with the fixed releases is open),
  so no notes PR has merged since 2026-10-26 and this branch stacks a sixth day. Owner's call.

## 2026-11-30

Same method as 2026-11-29 (repository search for stars, forks and last push; anonymous shallow
clones under the scratchpad for commits, tags and READMEs). "Last 24 h" means commits dated
2026-11-29 06:00 UTC or later. This branch is stacked on the 2026-11-29 notes, which are not on
`main` yet.

| Repository | Stars / forks (11-29 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 926 / 94 → 929 / 94 | 2026-11-22 | none | Latest tag `v0.4.2` (2026-11-05). |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 324 / 29 → 326 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 168 / 24 | 2026-10-27 | none | Quiet; no tag. GPL-3.0: nothing copied. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-11-29 | 1 commit | Soak tooling only: its log classifier accepts a `Caused by` header and a blank line. Still at `v0.1.0`. Its `docs/benchmarks.md` (read today for the weekly table) publishes **50 concurrent sparse checkouts** of one directory through one local daemon against three git clone modes: 9.3–22.1× faster cold, server CPU 0.09 s against git's 18–29 s, 0.91 MiB sent against 289–800 MiB; and a stated miss: 1.7× slower than a git mirror clone when warm (per-process start-up). |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 30 / 2, 24 / 0, 32 / 4 (unchanged) | 11-24, 11-05, 11-16 | none | Quiet. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-11-27 | none | Still at `v0.1.2`. AGPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-11-29 (05:13 UTC) | none | Still at `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-11-27 | none | Quiet. |

New repositories created after 2026-10-13 matching the searches: none reached 5 stars (the
8- and 10-star `scion` repositories are still phone device trees).

### What it means for Scion

- **Checkout fan-out is measured elsewhere, not here.** The post's load is CI checkouts, many at
  once; Scion's benchmarks time one checkout at a time (`docs/BENCHMARKS.md`, `bench-real`), so
  there is no number for what N simultaneous sparse checkouts cost the server. This run's issue
  proposes one `bench-real` row for it, measured directly against `scion-server` now, so Phase 4's
  cache tier has a baseline to beat.
- **Still blocking: our CI.** `cargo-deny` fails on `main` (two unmaintained-crate advisories
  remain after #305, a `deny.toml` policy choice), so no notes PR has merged since 2026-10-26 and
  this branch stacks a fifth day. Owner's call.

### Weekly: ahead / behind (2026-11-30)

From each README and docs as stated today; ✓ stated, – absent or stated as not done, ? not
stated. Scion's column is from its own README and `docs/ROADMAP.md` on `main` (unchanged since
2026-10-26). Three projects join the table: `veil` (RKKatakam), `gion` (baz-scm, a client for
git forges, not a server) and `stigenai` (the former `OpenCSGs/scion`). `graft (Y)` is
`yuchenZhangTG/graft`, `graft (T)` is `TheDancingDeveloper-org/graft`; `kianaaa19` is dropped
(quiet since 2026-10-18, 0 stars).

| Feature | Scion | CarterT27 | tinyhumansai | bnsd55 | stigenai | veil | graft (T) | graft (Y) | feder-cr | gion |
|---|---|---|---|---|---|---|---|---|---|---|
| CLI | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ jj-style | ✓ | ✓ | ✓ | ✓ |
| Server-side land | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ batched | ✓ | ✓ server-side merge | ✓ | – client only |
| Persistent store | ✓ Postgres + S3 | ✓ CockroachDB + S3 | ✓ SQLite, files | ✓ Postgres or SQLite + files | ✓ SQLite or Postgres + S3 | ✓ Postgres + S3 | ? | ✓ SQLite + S3 | ✓ SQLite or Postgres + object store | – |
| Derived data | ✓ | ✓ | ✓ | ✓ | ✓ | ? | ? | ? | ✓ | – |
| Daemon / cache tier | – (Phase 4) | ✓ | ✓ | ✓ (+ read-only NFS mount, exp.) | ✓ daemon + regional cache | ? | ✓ node | ✓ daemon + FUSE | ✓ | – |
| Git import | ✓ | ✓ | ? | ✓ | ✓ | – no git interop | ✓ | ? | ✓ shadow mode | n/a (reads git) |
| Git gateway | – non-goal | – | – | – | ✓ | – | – export only | – | ? | n/a |
| Auth | ✓ GitHub, SPs, ACLs | ✓ tokens | ? | ✓ access file, tickets, TLS | ✓ tokens, OIDC, GitHub, ACLs | ✓ passkeys, per-folder | ✓ tokens | ? | ✓ per-agent tokens | ✓ forge token |
| Web UI | ✓ | ? | ✓ | – | ✓ browse | ✓ | ? | ✓ | ? | – |
| HTTP API | ✓ | ? | ✓ | – | ? | ? | ? | ? | ? | – |
| MCP | ✓ | ? | ? | – | ✓ | ? | ✓ (+ LSP) | ? | ? | ? |
| Benchmark | ✓ single checkouts | ✓ | ✓ | ✓ 50 concurrent checkouts | ✓ vs git + a peer | ✓ cluster | ✓ | claim only | ✓ | ✓ |
| Release | – (Phase 9) | – | – | ✓ v0.1.0, signed | ✓ v0.1.12, image | – | ✓ v0.1.2, image | – | ✓ v0.4.2 | ✓ v0.7.0 |

**Ahead:** web UI, HTTP API and MCP together on Postgres + S3 with GitHub sign-in and
directory ACLs; one project (stigenai) now states nearly the same set (minus a documented HTTP
API) and adds a daemon, a regional cache, a git gateway and releases, so this lead is no longer
unique. **Behind:** no daemon/cache tier (seven of nine others), no tagged release (six of nine),
and no concurrent-checkout number. The largest gap is still that `main` has not moved in five
weeks: every item above needs a merged PR first.

## 2026-11-29

Same method as 2026-11-28 (repository search for stars, forks and last push; anonymous shallow
clones under the scratchpad for commits and tags). "Last 24 h" means commits dated 2026-11-28
06:00 UTC or later. This branch is stacked on the 2026-11-28 notes, which are not on `main` yet.

| Repository | Stars / forks (11-28 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 957 / 96 → 926 / 94 | 2026-11-22 | none | Search reports fewer stars again (1,014 on 11-27); recorded as reported. Latest tag `v0.4.2` (2026-11-05). |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 324 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 166 / 24 → 168 / 24 | 2026-10-27 | none | Quiet; no tag. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-11-26 | none | Still at `v0.1.0`. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 30 / 2, 24 / 0, 32 / 4 (unchanged) | 11-24, 11-05, 11-16 | none | Quiet. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-11-27 | none | Still at `v0.1.2`. AGPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-11-29 | none on the default branch | Pushed today, but the default branch ends at the 11-27 merge (parallel tree and commit reads in its git gateway's upload path); the push went to another branch. Still at `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-11-27 | none | Quiet. |

New repositories created after 2026-10-13 matching the searches: none reached 5 stars. Two
repositories named `scion` with 8 and 10 stars are phone device trees, not source control.

### What it means for Scion

- **A quiet day:** no commit, tag or README change on any tracked default branch. No issue filed
  this run.
- **Still blocking: our CI.** Every PR based on `main` fails `cargo-deny` on advisories in
  `Cargo.lock` (see 2026-11-28), so none of the notes PRs since 2026-10-27 has merged and this
  branch stacks a fourth day. #305 is open; `url` probably needs to be added to it. Owner's call.

## 2026-11-28

Same method as 2026-11-27 (repository search for stars, forks and last push; anonymous shallow
clones under the scratchpad for commits and tags). "Last 24 h" means commits dated 2026-11-27
06:00 UTC or later. This branch is stacked on the 2026-11-27 notes, which are not on `main` yet.

| Repository | Stars / forks (11-27 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 1,014 / 101 → 957 / 96 | 2026-11-22 | none | Search reports fewer stars than yesterday (likely index lag, recorded as reported). Latest tag `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 323 / 29 → 324 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 165 / 24 → 166 / 24 | 2026-10-27 | none | Quiet; no tag. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 | 2026-11-26 | none | Still at `v0.1.0`. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil), [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft), [baz-scm/gion](https://github.com/baz-scm/gion) | 30 / 2, 24 / 0, 32 / 4 (unchanged) | 11-24, 11-05, 11-16 | none | Quiet; `gion` still at `v0.7.0`. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-11-27 | 7 commits | **Tag `v0.1.2`** (2026-11-26): static musl Linux archives with `SHA256SUMS` and a container image per tag; macOS dropped from the release for now. Last day: README, user guide, status and roadmap rewritten; the mirror imports a fresh repository with its token alone. AGPL-3.0: nothing copied. |
| [stigenai/scion](https://github.com/stigenai/scion) | 0 / 0 | 2026-11-28 | 1 merge | Appears to be the former `OpenCSGs/scion` (missing from search since 11-26): same tag line, now at `v0.1.12`, and its install command still points at the old owner. Last day: its git gateway's upload path reads trees and commits in parallel. README leads with a benchmark table against git and one other implementation on a third project's public workload set (1k and 10k files) plus one real repository, and a four-agent landing demo GIF. |
| `yumaitau/yuma-agent-git` | 0 / 0 | 2026-11-27 | 1 commit | Dependency security bumps only. |

New repositories created after 2026-10-13 matching the searches: none reached 5 stars.

### What it means for Scion

- **A shared, third-party workload set.** One project now benchmarks itself against git and a
  peer on another project's published workloads rather than its own. Scion's `bench-real` already
  runs peers on one real slice (6.10, 10.10); the peer adapters cover it, no new issue.
- **Release packaging** (static musl archives, checksums, image per tag) keeps spreading; Phase 9
  (9.2, 9.5) and #281 cover it. No issue filed this run.
- **Still blocking: our CI.** `cargo-deny` fails on advisories in `Cargo.lock` (zstd-safe,
  zstd-sys, pulldown-cmark, rmcp, url) on every PR based on `main`, so no notes PR has merged
  since 2026-10-26. #305 takes most of the fixed releases; `url` may need adding. Owner's call.

## 2026-11-27

Same method as 2026-11-26 (repository search for stars, forks and last push; anonymous shallow
clones under the scratchpad for commits and tags). "Last 24 h" means commits dated 2026-11-26
06:00 UTC or later. This branch is stacked on the 2026-11-26 notes, which are not on `main` yet.

| Repository | Stars / forks (11-26 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 976 / 100 → 1,014 / 101 | 2026-11-22 | none | Passed 1,000 stars; no new commit. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 321 / 27 → 323 / 29 | 2026-10-16 | none | Quiet; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 163 / 24 → 165 / 24 | 2026-10-27 | none | Quiet; no tag. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 → 30 / 5 | 2026-11-26 | 3 commits | A reopen right after a drop or refused open waits for the store lock (test); two dependency-bump PRs. Still at `v0.1.0`. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet. |
| [RKKatakam/veil](https://github.com/RKKatakam/veil) | 30 / 2 → 30 / 2 | 2026-11-24 | none | Quiet since its README rewrite; about 2,000 commits since 2026-10-26. README benchmark claims unchanged (207 batched landings/s on one `main` across a cloud cluster; exactly-once landing through a server failover; 3.1× faster default clone than git on a 1 GB project). |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 | 2026-11-05 | none | Quiet. |
| [baz-scm/gion](https://github.com/baz-scm/gion) | 32 / 4 | 2026-11-16 | none | Latest tag `v0.7.0`. |

New repositories created after 2026-10-13 matching the searches: none reached 5 stars
(`stigenai/scion`, 0 stars, was pushed today).

### What it means for Scion

- No new direction since yesterday. Each claim above already has an open idea issue: sustained
  land throughput (#317), exactly-once landing through a server failover (#306), newest green
  `main` (#319), bisect (#274). No issue filed this run.
- **Our CI is red for reasons outside the diff**, so the daily notes PRs (2026-10-27 onward) stay
  unmerged: on #320 the `fmt + clippy + test` job died with a linker bus error (signal 7) on the
  self-hosted runner, and `cargo-deny` failed on advisories. Both need the owner.

## 2026-11-26

First reading since 2026-10-26. Repository search answered (stars, forks, last push and license
below are from it); per-repository API calls were not used, so commits and tags come from
anonymous shallow clones under the scratchpad and features from each README as the project
states it. "Last 24 h" means commits dated 2026-11-25 or later.

| Repository | Stars / forks (10-26 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 988 / 97 → 976 / 100 | 2026-11-22 | none | Still the most-starred; stars slightly down. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 245 / 19 → 321 / 27 | 2026-10-16 (as search reports it) | none | Stars keep growing without new commits; last default-branch commits are mid-October (benchmarks, daemon hit rate, a landing soak). No tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 119 / 18 → 163 / 24 | 2026-10-27 | none | Quiet; README reframed around its benchmark chart against git. GPL-3.0: nothing copied. No tag. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 3 → 30 / 5 | 2026-11-25 | 8 commits | **Tag `v0.1.0`** (tagged commit dated 2026-11-01, "the publish path runs") and ~450 commits since 10-27. README now links a "verify a release" page: signed tag, checksums and attestations. Last day's subjects: GOAWAY at a connection age with the client resending calls the server never processed; land-model test failures carry the server state; per-RPC metrics without per-RPC strings; nextest in CI. |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 → 0 / 0 | 2026-10-18 | none | Quiet. |
| `rizaust/open-scion`, `adrianchifor/scn`, `yumaitau/yuma-agent-git` | 3→4, 1→2, 0 | 10-14, 10-17, 11-09 | none | Quiet. |
| `OpenCSGs/scion`, `hermes98761234/sgit` | not read | – | – | Missing from search results today. |
| **new:** [RKKatakam/veil](https://github.com/RKKatakam/veil) | 30 / 2 | 2026-11-24 | none | Rust, Apache-2.0, created 2026-11-03. A jj-style client on a central server. README states: per-folder permissions on every read, batched landings in one compare-and-swap, **land first, test after: agents start from the newest green `main`, and the server auto-bisects a failure and reverts the culprit**, client-side encryption of secret-looking files, a passkey web UI, and a multi-machine cloud benchmark dated 2026-11-20/21 with an "honest misses" list (e.g. 393 branch pushes/s). Tag `pre-git-removal` only. |
| **new:** [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 | 2026-11-05 | none | Apache-2.0, created 2026-11-02. Virtualized workspaces: FUSE lower layer with on-demand chunk fetch plus a native copy-on-write upper layer; claims a writable workspace at any commit in < 50 ms regardless of repository size; a cloud linearizable store for branch CAS and agent leases. No tag. |
| **new:** [baz-scm/gion](https://github.com/baz-scm/gion) | 32 / 4 | 2026-11-16 | none | Go, created 2026-10-15. Not a server: a git client for agents that fetches only what is needed from git forges; releases published; first-screen chart claims a full-tree grep of a 510k-file repository in 3.49 s vs 203 s for git. |

Also seen (0–3 stars, not tracked): about fifteen more Scion-inspired repositories created
since 2026-10-14, among them `utopia-ia/elffuss-braid` (3), `garyships/kudzu` (2), and several
one-commit clones and explainers.

### What it means for Scion

- **Land first, test after.** The post's own example of a tool built on the source-control API
  (automated bisect and revert after a post-merge failure) is now stated as built by one project,
  together with "start from the newest green `main`". Scion has `scn bisect` as an open idea
  (#274) and a server-side revert (5.10), but no record of which landed changeset passed CI, so
  an agent cannot ask for "the newest green `main`". This run's issue proposes that first step.
- **Releases.** Two more tracked projects now have a tag; one documents release verification
  (signed tag, checksums, attestations). Scion's Phase 9 (9.2 binaries, #281 provenance) covers
  it; no new issue.
- **Virtualized workspaces** with a sub-50 ms claim: Phase 8 (planned) and #295 (`scn mount`)
  already cover the first step; no new issue.
- **Benchmarks with misses listed.** One new README publishes its misses next to its wins;
  Scion's `docs/BENCHMARKS.md` already keeps a misses list.
- **Graceful connection handover** (GOAWAY plus client resend of unprocessed calls) is #179's
  territory; no new issue.

## Older readings (more than 30 days, one line each)

- **2026-10-26:** three new small projects (Go client over git, an edge-platform TypeScript one, a docs-only one); two projects tagged first releases, one added a git gateway (non-goal); weekly table: Scion ahead on web UI + HTTP API + MCP + GitHub sign-in + ACLs, behind on daemon tier and release (#265 filed).
- **2026-10-25:** search answered, nothing new; one project vanished from search under its old spelling.
- **2026-10-24:** stars back from repository pages; nine projects new to the notes listed.
- **2026-10-23:** stars missing (API and pages refused); commits from anonymous clones only; a second run the same day.
- **2026-10-22:** stars missing; anonymous clones only.
- **2026-10-21:** token refused; `competitive-stars.csv` started, backfilled.
- **2026-10-19:** first-screen presentation table by repository; new projects since 10-18 marked.
- **2026-10-18:** first reading: presentation techniques (topics, description, benchmarks near the top, "what it is not" early).
