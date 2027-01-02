# Competitive notes

Other open-source projects inspired by Anthropic's
[*Redesigning source control at Anthropic*](https://www.anthropic.com/research/redesigning-source-control).
This file records only how they **present** themselves, to learn presentation technique.
Scion takes no code, design decision or architecture from them, and copies no text or image
from any of them (several are GPL-licensed). None of these names or links belong in the
README.

## 2027-01-02

Quiet day. Compared with 2027-01-01. Figures from the GitHub search API; tags from anonymous
`ls-remote`, branch activity from a blob-less clone in `/tmp`.

| Repository | Stars / forks (01-01 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 843 / 93 → 845 / 93 | 2026-11-22 | none | Two stars up. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 378 / 34 → 379 / 34 | 2026-12-20 | none | Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 193 / 25 → 193 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 32 / 5 → 32 / 5 | 2026-12-30 | none | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `TheDancingDeveloper-org/graft` | 0 | 01-01 | one dependency-bot commit (CI action bumps) | Latest tag still `v0.1.3`. |
| `stigenai/scion`, `yumaitau/yuma-agent-git` | 0, 1 | 12-31, 12-30 | none | Latest stigenai tag still `v0.1.12`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `VishiATChoudhary/graft` | 4, 3, 0, 1 | 10-14 … 10-18 | none | Unchanged. |

New since 01-01: none with five or more stars. The four searches (created after 2026-10-13;
"scion" with "source control", "monorepo" or "anthropic"; "redesigning source control")
returned only the known projects and zero-to-three-star repositories, none created since
yesterday.

### What it means for Scion

- Nothing changed; no issue opened. The 2026-12-28 weekly table stands; the next one is due
  Monday 2027-01-04.

## 2027-01-01

Quiet day. Compared with 2026-12-31. Figures from the GitHub search API (direct lookups for
other owners are still refused to this routine); tags from anonymous `ls-remote`, branch
activity from a blob-less clone in `/tmp`.

| Repository | Stars / forks (12-31 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 843 / 93 → 843 / 93 | 2026-11-22 | none | Unchanged. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 378 / 34 → 378 / 34 | 2026-12-20 | none | Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 193 / 25 → 193 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 32 / 5 → 32 / 5 | 2026-12-30 | none | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion` | 0 | 12-31 | one merged PR | Working-copy test coverage and dependency-lock refresh for its benchmark builds. Latest tag still `v0.1.12`. |
| `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git` | 0, 1 | 12-23, 12-30 | none | Latest graft tag still `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `VishiATChoudhary/graft` | 4, 3, 0, 1 | 10-14 … 10-18 | none | Unchanged. |

New since 12-31: none with five or more stars. The four searches (created after 2026-10-13;
"scion" with "source control", "monorepo" or "anthropic"; "redesigning source control")
returned only the known projects and zero-to-four-star repositories, none created since
yesterday.

### What it means for Scion

- Nothing changed; no issue opened. The 2026-12-28 weekly table stands; the next one is due
  Monday 2027-01-04.

## 2026-12-31

Quiet day. Compared with 2026-12-30. Figures from the GitHub search API (direct lookups for
other owners are still not available to this routine); tags from anonymous `ls-remote`,
branch activity from a blob-less clone in `/tmp`.

The 2026-12-24 … 2026-12-30 sections below come from their runs' pull requests, which stayed
open behind the `cargo fmt` failure on `main` (fixed by #386 on 12-30, after those runs' CI).
This file now carries them so the history has no gap.

| Repository | Stars / forks (12-30 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 842 / 93 → 843 / 93 | 2026-11-22 | none | One star back. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 378 / 34 → 378 / 34 | 2026-12-20 | none | Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 192 / 25 → 193 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 32 / 5 → 32 / 5 | 2026-12-30 | dependency-bot branch only | `main` unchanged since 11-29. Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion`, `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git` | 0, 0, 1 | 12-30, 12-23, 12-30 | none since yesterday's notes | Latest tags still `v0.1.12` and `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `VishiATChoudhary/graft` | 4, 3, 0, 1 | 10-14 … 10-18 | none | Unchanged. |

New since 12-30: none with five or more stars. Searches for repositories created after
2026-10-13 matching "scion" with "source control", "monorepo" or "anthropic", or
"redesigning source control", found only zero-to-four-star projects. The 12-30 zero-star
newcomer pair now shows up as four repositories from one organization (two editions, a demos
repository and a website), all at zero stars. Two other zero-star hits created 12-30 were an
empty `scion` repository and an unrelated multi-agent framework.

### What it means for Scion

- Nothing changed; no issue opened. The 2026-12-28 weekly table stands. The newcomer
  organization's website is a presentation move, but none of its repositories has stars yet.

## 2026-12-30

Compared with 2026-12-23, the last notes on `main`. The 12-24 … 12-29 runs wrote their notes
in pull requests that are still open behind the CI break on `main`, so those days were not in
this file at the time. Figures from the GitHub search API (direct lookups for
other owners are still not available to this routine); tags and branch activity from anonymous
`ls-remote` and blob-less clones in `/tmp`.

| Repository | Stars / forks (12-23 → today) | Last push | Since 12-23 | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 871 / 95 → 842 / 93 | 2026-11-22 | none | Lost 29 stars and 2 forks without a push. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 372 / 34 → 378 / 34 | 2026-12-20 | none | Six stars without a push. Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 189 / 25 → 192 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 32 / 5 | 2026-12-23 | dependency-bot branch only | `main` unchanged since 11-29. Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion` | 0 | 12-30 | branch work, no new tag | Post-quantum hybrid key exchange for TLS merged 12-23; branches on 12-29 add a blame test that requires zero single-changeset reads. Latest tag still `v0.1.12`. |
| `TheDancingDeveloper-org/graft`, `yumaitau/yuma-agent-git` | 0, 1 | 12-23, 12-30 | pushes, no new tag | Latest graft tag still `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `VishiATChoudhary/graft` | 4, 3, 0, 1 | 10-14 … 10-18 | none | Unchanged. |

New since 12-23: none with five or more stars. Searches for repositories created after
2026-12-22 matching "scion", "openscion", "monorepo scion", "redesigning source control" or
"source control anthropic" found two zero-star newcomers in the same space (a Rust/JS pair
describing a version control system "for people and AI agents", created today, and a Go
source-control server for mixed human/agent teams, created 12-26), plus unrelated projects
(a macOS compatibility layer, a tabletop character sheet, a car-parts site, a companion for
another vendor's agent tool). Revisit the two newcomers if they reach five stars.

### What it means for Scion

- Nothing important changed; no issue opened. The blame-without-per-changeset-reads test seen
  on a zero-star project matches invariant 1 (no linear scans); worth checking that Scion's own
  blame path has an equivalent bound test, but it is not a competitor lead.

## 2026-12-29

No runs since 2026-12-23, so "last 24 h" below covers 12-23 → today. Figures from the GitHub
search API (direct lookups for other owners are still unavailable to this routine). Tags come
from anonymous `ls-remote` and commit titles from shallow anonymous clones in `/tmp`.

| Repository | Stars / forks (12-23 → today) | Last push | Since 12-23 | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 871 / 95 → 842 / 93 | 2026-11-22 | none | Lost 29 stars without a push. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 372 / 34 → 378 / 34 | 2026-12-20 | none | Six stars without a push. Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 189 / 25 → 192 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-23 | one dependency-bump commit (23 cargo updates) | Still `v0.1.0`. README unchanged in substance. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion` | 0 / 0 | 2026-12-29 | about 15 commits | Work on not printing S3 endpoints, leader URLs or credentials in errors and logs, and on the SDK retrying safe land-path calls after a lost connection. Latest tag still `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 1 / 0 | 2026-12-26 | one security dependency bump | No tag. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-12-23 | none after 12-23 06:00 | Latest tag still `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `VishiATChoudhary/graft` | 4, 3, 0, 1 | 10-14 … 10-18 | none | Unchanged. |

New since 12-23: none with five or more stars. Searches for repositories created after
2026-12-22 matching "scion" or "redesigning source control" returned only unrelated
projects (game and tabletop projects, OS package sets, a companion tool for an unrelated
agent product of the same name). The broader "scion" + "source control" / "monorepo" /
"anthropic" searches since 2026-10-13 found no new names at five stars or more.

### What it means for Scion

- Quiet week. No benchmark claims, releases or roadmap changes. The 2026-12-21 weekly table
  stands; the next one is due Monday 2027-01-04.
- The one active small project's theme, keeping configured URLs and credentials out of error
  text, is general hygiene, not a feature gap. No issue opened.

## 2026-12-28

Quiet day; Monday, so the weekly table follows. Figures from the GitHub search API (direct
lookups for other owners are not available to this routine); tags from anonymous `ls-remote`;
PR titles from the search API. The 2026-12-24 … 2026-12-27 sections are still in the open notes
PRs (#381–#384), held because `main`'s CI is red: `fmt + clippy + test` fails `cargo fmt
--check` on one route line in the server's HTTP API module. Today's comparison uses the 12-27
figures.

| Repository | Stars / forks (12-27 → today) | Last push | Since 12-27 | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 841 / 93 → 843 / 93 | 2026-11-22 | none | Still drifting around 840 (871 on 12-23). |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 376 / 34 → 377 / 34 | 2026-12-20 | none | Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 191 / 25 → 192 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-23 | none | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Repository description now claims workspaces in under 30 ms (the README claim read on 12-19 was under 50 ms); no code pushed since 11-05, no method published. |
| `stigenai/scion` | 0 / 0 | 2026-12-28 | PRs opened: land-path SDK calls repeated after a lost connection; fixed arrays in its git delta scans; credentials from option values kept out of errors and logs; last bytes delivered at close. PR closed: the blame fix seen open on 12-27. | Latest tag still `v0.1.12`. |
| `yumaitau/yuma-agent-git`, `TheDancingDeveloper-org/graft`, `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `VishiATChoudhary/graft` | 1, 0, 4, 3, 0, 1 | 10-14 … 12-26 | none | Latest `graft` tag still `v0.1.3`. |

New since 12-27: none with five or more stars. Search hits created 2026-12-27/28 share the
name only (the agent-oversight CLI pair seen yesterday, a companion for another product called
Scion, an empty repository, a game page). "redesigning source control" still matches only
`bnsd55/openscion`.

### Weekly ahead / behind

Last taken 2026-12-21 (above). No README or doc read this week changed a cell; the only edit is
the `yuchenZhangTG/graft` benchmark claim. `?` means the README and docs do not say.

| Feature | Scion | CarterT27 | tinyhumansai | bnsd55 | kianaaa19 | stigenai | graft (TheDancingDeveloper-org) | graft (yuchenZhangTG) | feder-cr |
|---|---|---|---|---|---|---|---|---|---|
| CLI | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Server-side land | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ server-side merge | ✓ |
| Persistent store | ✓ Postgres + S3 | ✓ CockroachDB + S3 | ✓ SQLite, files | ✓ SQLite + files, Postgres | ✓ SQLite | ✓ SQLite or Postgres + S3 | ? | ✓ SQLite or S3 / GCS + Spanner | ✓ SQLite or Postgres + object store |
| Derived data | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ? | ? | ✓ |
| Daemon / cache tier | – planned | ✓ | ✓ | ✓ | – | ✓ | ✓ node | ✓ `graftd` + FUSE | ✓ |
| Git import | ✓ | ✓ | ? | ✓ | ? | ? | ✓ | ? | ✓ shadow mode |
| Git gateway | – non-goal | – | – | – | – | ✓ | – export only | – | ? |
| Auth | ✓ GitHub, service principals, directory ACLs | ✓ tokens | ? | ✓ tokens, tickets | ✓ passwords, tokens | ✓ tokens, OIDC / GitHub, organizations | ✓ tokens | ? | ✓ per-agent tokens |
| Web UI | ✓ | ? | ✓ | ? | ✓ | ✓ browse pages | ? | ✓ with code search | ? |
| HTTP API | ✓ | ? | ✓ | ? | ✓ | ? | ? | ? | ? |
| MCP | ✓ | ? | ? | ? | – | ✓ | ✓ (+ LSP) | ? | ? |
| Benchmark | ✓ published method | ✓ | ✓ | ✓ | – | ✓ third-party suite | ✓ | claim only (< 30 ms workspace) | ✓ concurrent writers |
| Release | – in progress | – | – | ✓ `v0.1.0` | – | ✓ `v0.1.12` | ✓ `v0.1.3` | – | ✓ `v0.4.2` |

**Ahead:** unchanged — the only project with web UI, HTTP API and MCP together, GitHub sign-in
and directory ACLs, on Postgres + S3 with a published benchmark method.
**Behind:** unchanged — release (four projects tagged; #356, #281), daemon / cache tier (seven
projects; #295), first-try weight (#265). A red `main` since 2026-12-23 also keeps Scion's own docs
from landing, which is the more urgent gap this week.

### What it means for Scion

- No feature, release or benchmark moved; no issue opened (the newest claim is a faster number
  without a method, and #295 / #345 already cover workspaces and benchmarks).
- One project keeps credentials given as option values out of error messages and logs; worth a
  glance at how `scn` and `scion-server` print option errors, too small for an issue.
- `main` needs the one-line `cargo fmt --all` fix before any of the five notes PRs can merge.

## 2026-12-27

Quiet day; Sunday, so no weekly table (next one Monday 2026-12-28). Figures from the GitHub
search API; tags from anonymous `ls-remote`; commit and PR titles from the search API. The
2026-12-24 … 2026-12-26 sections are in the still-open notes PRs (#381–#383), held because
`main`'s CI is red on a rustfmt change (see #383); today's comparison uses the 12-26 figures.

| Repository | Stars / forks (12-26 → today) | Last push | Since 12-26 | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 841 / 93 → 841 / 93 | 2026-11-22 | none | Unchanged. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 376 / 34 → 376 / 34 | 2026-12-20 | none | Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 191 / 25 → 191 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-23 | none | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion` | 0 / 0 | 2026-12-27 | PR merged: changeset prefixes need 12 characters; PR open: blame keeps a parent whose exact file a merge took | Latest tag still `v0.1.12`. |
| `yumaitau/yuma-agent-git` | 1 / 0 | 2026-12-26 | one commit: security bump of its web worker's bundler | No tag. |
| `TheDancingDeveloper-org/graft`, `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `VishiATChoudhary/graft` | 0, 4, 3, 0, 1 | 10-14 … 12-23 | none | Latest `graft` tag still `v0.1.3`. |

New since 12-26: none with five or more stars. Two zero-star repositories created 2026-12-26
(`AgenticCore/scion-orchard-js`, `AgenticCore/scion-orchard-rs`, an agent-oversight CLI)
match "scion" by name only. Other searches ("redesigning source control"; "scion" with
"monorepo", "source control" or "anthropic", ≥ 5 stars) returned only projects already listed.

### What it means for Scion

- Nothing changed in features, releases or benchmarks; the 2026-12-21 weekly table and the
  2026-12-22 "map the post to the docs" idea stand. No issue opened.
- Unique-prefix length for changeset ids is now a setting in one project (12 characters); a
  small usability detail, not an idea worth an issue.

## 2026-12-26

Quiet day; Saturday, so no weekly table. Figures from the GitHub search API (direct lookups for
other owners are still refused to this routine); tags from anonymous `ls-remote`; commit titles
from the commit search API.

| Repository | Stars / forks (12-23 → today) | Last push | Since 12-23 | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 871 / 95 → 841 / 93 | 2026-11-22 | none | Lost 30 stars and 2 forks without a push, most likely accounts removed by GitHub. Latest tag still `v0.4.2`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 372 / 34 → 376 / 34 | 2026-12-20 | none | Four stars without a push. Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 189 / 25 → 191 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-23 | a push; no default-branch commit found by search | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion` | 0 / 0 | 2026-12-25 | one merge: TLS moved to a post-quantum-capable crypto backend | Latest tag still `v0.1.12`. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-12-23 | push, no new tag | Latest tag still `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `yumaitau/yuma-agent-git`, `VishiATChoudhary/graft` | 4, 3, 0, 1, 1 | 10-14 … 12-10 | none | Unchanged. |

New since 12-23: none with five or more stars. Searches for repositories created after
2026-12-22 matching "scion", "redesigning source control", "scion monorepo", "scion anthropic"
or "source control anthropic" returned only unrelated projects (a course project, an OS package
set, an asset tracker, an editor-panel extension).

### What it means for Scion

- Nothing changed in features, releases or benchmarks; the 2026-12-21 weekly table and the
  2026-12-22 "map the post to the docs" idea stand. No issue opened. The next weekly table is
  due Monday 2026-12-28.

## 2026-12-25

Quiet day. Figures from the GitHub search API (direct lookups for other owners are not
available to this routine); tags from anonymous `ls-remote`. The 2026-12-24 section is in an
unmerged notes PR (its CI stopped on a self-hosted runner with a full disk); the "12-24"
column below uses its figures.

| Repository | Stars / forks (12-24 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 839 / 93 → 840 / 93 | 2026-11-22 | none | The 12-24 drop (871 → 839) held; it was a count correction, not a trend. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 373 / 34 → 374 / 34 | 2026-12-20 | none | Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 191 / 25 → 191 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-23 | none | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion`, `TheDancingDeveloper-org/graft` | 0, 0 | 12-25, 12-23 | a push (first), no new tag | Latest tags still `v0.1.12` and `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `yumaitau/yuma-agent-git`, `VishiATChoudhary/graft` | 4, 3, 0, 1, 1 | 10-14 … 12-10 | none | Unchanged. |

New since 12-24: none with five or more stars. Searches for repositories created after
2026-12-21 matching "scion", "redesigning source control" or "source control anthropic"
returned only unrelated projects (a site redirect, an OS package set, a network course
project, an asset tracker, two desktop assistants).

### What it means for Scion

- Nothing changed; the 2026-12-21 weekly table and the 2026-12-22 "map the post to the docs"
  idea stand. No issue opened. Next weekly table: Monday 2026-12-28.

## 2026-12-24

Quiet day. Figures from the GitHub search API (direct lookups for other owners are not
available to this routine); tags from anonymous `ls-remote`, branches from a blobless clone
in `/tmp`.

| Repository | Stars / forks (12-23 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 871 / 95 → 839 / 93 | 2026-11-22 | none | Search reports 32 fewer stars and 2 fewer forks with no push; likely a count correction on GitHub's side. Watch tomorrow. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 372 / 34 → 373 / 34 | 2026-12-20 | none | Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 189 / 25 → 191 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. Stars keep coming without pushes. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-23 | a dependency-bot branch only | `main` unchanged since 2026-11-29; still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion`, `TheDancingDeveloper-org/graft` | 0, 0 | 12-23, 12-23 | pushes, no new tag | Latest tags still `v0.1.12` and `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `yumaitau/yuma-agent-git`, `VishiATChoudhary/graft` | 4, 3, 0, 1, 1 | 10-14 … 12-10 | none | Unchanged. |

New since 12-23: none with five or more stars. Searches for repositories created after
2026-12-20 matching "scion source control", "scion monorepo", "scion anthropic",
"redesigning source control" or "agent monorepo source control" returned nothing. A
10-star `scion` repository created 2026-11-24 is an unrelated macOS-compatibility layer.

### What it means for Scion

- Nothing changed; the 2026-12-21 weekly table and the 2026-12-22 "map the post to the docs"
  idea stand. No issue opened. Next weekly table: Monday 2026-12-28.

## 2026-12-23

Quiet day. Figures from the GitHub search API (direct lookups for other owners are not
available to this routine); tags from anonymous `ls-remote`.

| Repository | Stars / forks (12-22 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 871 / 95 → 871 / 95 | 2026-11-22 | none | Unchanged. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 370 / 34 → 372 / 34 | 2026-12-20 | none | Two stars without a push. Still no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 187 / 25 → 189 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-16 | none | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion`, `TheDancingDeveloper-org/graft` | 0, 0 | 12-23, 12-23 | pushes, no new tag | Latest tags still `v0.1.12` and `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `yumaitau/yuma-agent-git`, `VishiATChoudhary/graft` | 4, 3, 0, 1, 1 | 10-14 … 12-10 | none | Unchanged. |

New since 12-22: none with five or more stars. Searches for repositories created after
2026-12-20 matching "scion", "redesigning source control" or "source control anthropic"
returned only unrelated projects (a personal site, an OS package set, a network-architecture
course project, a game mod).

### What it means for Scion

- Nothing changed; the 2026-12-21 weekly table and the 2026-12-22 "map the post to the docs"
  idea stand. No issue opened.

## 2026-12-22

Quiet day. The GitHub search API answered (direct repository lookups for other owners are not
available to this routine); star counts, push dates and topics come from search, and tags from
anonymous `ls-remote`.

| Repository | Stars / forks (12-21 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 870 / 94 → 871 / 95 | 2026-11-22 | none | Topics unchanged. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 370 / 34 → 370 / 34 | 2026-12-20 (per search) | none | Still no tag, no topics. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 185 / 25 → 187 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. Two stars without a push. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 31 / 5 → 31 / 5 | 2026-12-16 | none | Still `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion`, `TheDancingDeveloper-org/graft` | 0, 0 | 12-19, 12-18 | none | Latest tags still `v0.1.12` and `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `yumaitau/yuma-agent-git` | 4, 3, 0, 1 | 10-14, 10-17, 10-18, 12-10 | none | `yumaitau/yuma-agent-git` gained its first star. |

New since 12-21: none. Searches for repositories created after 2026-12-19/20 matching "scion",
"openscion", "redesigning source control" or "source control anthropic" returned only unrelated
projects (a website redirect, a game mod, voice assistants).

### What it means for Scion

- Nothing changed; the 2026-12-19 conclusions and the 2026-12-21 weekly table stand. Scion's
  topics are still the seven set on 2026-12-21; `postgres`, `s3` and
  `content-addressed-storage` remain the suggested additions (a repository setting for the
  owner).

### Second reading (16:40 UTC): one project not tracked before

Same star, fork, push and tag figures for every row above. A search for repositories whose
description names "redesigning source control" surfaced one project these notes had never
listed, though it predates them:

| Repository | Stars / forks | Created / last commit | License | Noted |
|---|---|---|---|---|
| [VishiATChoudhary/graft](https://github.com/VishiATChoudhary/graft) | 1 / 1 | 2026-10-13 / 2026-10-13 | Apache-2.0 | Go. Tags `v0.1.1`, `v0.1.2`. Five topics (`ai-agents`, `git`, `go`, `monorepo`, `version-control`). First screen: a bold one-line tagline, an independence note in a block quote, one paragraph on why Git's full-clone assumption no longer fits, then eight bold-lead bullets, one per design idea. It ends with a pointer to a design document that "maps each part of the post to code". No figure, no badge, no benchmark chart. |

It is the third project named "graft"; tell them apart by owner. Inactive since its first day.

### What it means for Scion (second reading)

- **Map the post to the docs.** The one technique worth noting is a document that walks the
  reference post section by section and points at where each part lives. Scion's FAQ already
  says how Scion relates to the post. A short "post section → Scion doc / status" table in
  `docs/ARCHITECTURE.md` would answer "how much of the design is built?" in one look, and say
  "planned" where that is the truth (daemon and cache tiers). A candidate for a later docs PR,
  not an issue.
- Nothing else changes; the weekly table stands, with one more column's worth of "–" for the
  daemon tier (this project's `gft mount` is a claim in its README, not checked here).

## 2026-12-21

Quiet day. The GitHub search API answered; star counts and topics come from it, and "last 24 h"
(since 2026-12-20 06:00 UTC) from anonymous shallow fetches of default branches and tag lists.

| Repository | Stars / forks (12-20 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 869 / 93 → 870 / 94 | 2026-11-22 | none | Topics unchanged (seven, including `scion`). |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 369 / 34 → 370 / 34 | 2026-12-20 (per search) | none visible | The search API's push date moved to 2026-12-20, but neither of its two branches (`main`, `hosting`) has a commit after 2026-10-17; the first screen is still the independence note, a star-history chart, then a benchmark table. No tag, no topics. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 185 / 25 → 185 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 → 31 / 5 | 2026-12-16 | none | Still one tag, `v0.1.0`; nine topics. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Unchanged. |
| `stigenai/scion`, `TheDancingDeveloper-org/graft` | 0, 0 | 12-19, 12-18 | none | Latest tags still `v0.1.12` and `v0.1.3`. |
| `rizaust/open-scion`, `adrianchifor/scn`, `kianaaa19/scionhub`, `yumaitau/yuma-agent-git` | 4, 3, 0, 0 | 10-14, 10-17, 10-18, 12-10 | none | Quiet. |

New since 12-20: none. Searches for repositories created after 2026-12-19 matching "scion",
"openscion" or "redesigning source control" returned nothing.

### What it means for Scion

- **Scion's topics are now set** (seven: `ai-agents`, `coding-agents`, `grpc`, `monorepo`,
  `rust`, `source-control`, `version-control`), closing the gap noted on 2026-12-20. Still
  missing from the set suggested then: `postgres`, `s3`, `content-addressed-storage`; the two
  most descriptive competitor sets both name their storage model. A repository setting for
  the owner, not a file change.
- Nothing else changed; the 2026-12-19 conclusions stand.

### Second reading (06:20 UTC) and weekly ahead / behind

A second run today, four and a half hours after the first: search returned the same star, fork
and push figures for every tracked repository, and no branch or tag moved (anonymous
`ls-remote`). New repositories created after 2026-12-19: one unrelated phone-recovery project
that shares the name. No issue opened.

Monday table, last taken 2026-10-26 (now in the one-line summary below). Columns that the
2026-12-19 reading did not change are carried over; `?` means the README and docs do not say.
The two projects named "graft" are told apart by owner.

| Feature | Scion | CarterT27 | tinyhumansai | bnsd55 | kianaaa19 | stigenai | graft (TheDancingDeveloper-org) | graft (yuchenZhangTG) | feder-cr |
|---|---|---|---|---|---|---|---|---|---|
| CLI | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Server-side land | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ server-side merge | ✓ |
| Persistent store | ✓ Postgres + S3 | ✓ CockroachDB + S3 | ✓ SQLite, files | ✓ SQLite + files, Postgres | ✓ SQLite | ✓ SQLite or Postgres + S3 | ? | ✓ SQLite or S3 / GCS + Spanner | ✓ SQLite or Postgres + object store |
| Derived data | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ? | ? | ✓ |
| Daemon / cache tier | – planned | ✓ | ✓ | ✓ | – | ✓ | ✓ node | ✓ `graftd` + FUSE | ✓ |
| Git import | ✓ | ✓ | ? | ✓ | ? | ? | ✓ | ? | ✓ shadow mode |
| Git gateway | – non-goal | – | – | – | – | ✓ | – export only | – | ? |
| Auth | ✓ GitHub, service principals, directory ACLs | ✓ tokens | ? | ✓ tokens, tickets | ✓ passwords, tokens | ✓ tokens, OIDC / GitHub, organizations | ✓ tokens | ? | ✓ per-agent tokens |
| Web UI | ✓ | ? | ✓ | ? | ✓ | ✓ browse pages | ? | ✓ with code search | ? |
| HTTP API | ✓ | ? | ✓ | ? | ✓ | ? | ? | ? | ? |
| MCP | ✓ | ? | ? | ? | – | ✓ | ✓ (+ LSP) | ? | ? |
| Benchmark | ✓ published method | ✓ | ✓ | ✓ | – | ✓ third-party suite | ✓ | claim only (< 50 ms workspace) | ✓ concurrent writers |
| Release | – in progress | – | – | ✓ `v0.1.0` | – | ✓ `v0.1.12` | ✓ `v0.1.3` | – | ✓ `v0.4.2` |

**Ahead:** still the only project with web UI, HTTP API and MCP together, GitHub sign-in and
directory ACLs, on Postgres + S3 with a published benchmark method. The lead is narrower than on
2026-10-26: `stigenai/scion` (0 stars) now states browse pages, MCP, OIDC / GitHub sign-in and
Postgres + S3; it does not state an HTTP API or directory-scoped grants.
**Behind:** release, from three tagged projects to four (`bnsd55/openscion` joined), with the
version-skew page that came with it (#356, #281); daemon / cache tier, from six projects to
seven (the newcomer's headline is fast writable workspaces; #295 is Scion's first step);
first-try weight (#265). Nothing in the table is new enough to justify a new issue.

## 2026-12-20

Quiet day. The GitHub search API answered; star counts come from it, and "last 24 h" (since
2026-12-19 06:00 UTC) from anonymous shallow fetches of default branches and tag lists.

| Repository | Stars / forks (12-19 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 868 / 93 → 869 / 93 | 2026-11-22 | none | Topics now include `scion` and `version-control` next to `coding-agents`. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 367 / 34 → 369 / 34 | 2026-10-16 | none | Still growing without commits; no topics set. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 185 / 25 → 185 / 25 | 2026-10-27 | none | GPL-3.0: metadata only. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 5 → 30 / 5 | 2026-12-16 | none | Still one tag, `v0.1.0`. |
| [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 → 24 / 0 | 2026-11-05 | none | Eight topics (`fuse`, `merkle-tree`, `content-addressed-storage`, `vfs`, …): the most descriptive topic set of the group. |
| `stigenai/scion`, `TheDancingDeveloper-org/graft` | 0, 0 | 12-19, 12-18 | none | No new tag. |

New since 12-19: none with stars. `LyLyTM/aidlc-scion` (0 stars, created 2026-12-17) is the
"AI-DLC" agent-team kit noted yesterday, not a source-control implementation.

### What it means for Scion

- **Topics are the cheapest discovery lever.** The two most descriptive projects set 7–8
  repository topics; Scion's topics are a repository setting the owner changes, not a file in
  this repository. Suggested set, unchanged since 2026-10-18: `source-control`,
  `version-control`, `monorepo`, `rust`, `postgres`, `s3`, `content-addressed-storage`,
  `coding-agents`.
- Nothing else changed; the 2026-12-19 conclusions stand.

## 2026-12-19

First section on `main` since 2026-10-26: the daily notes PRs from 2026-10-31 to 2026-12-18
were never merged (`cargo-deny` was red on `main` until #350 landed today), so this section
compares with the 2026-10-26 readings above. The GitHub search API answered; per-repository API
reads of other owners' repositories were refused, so commits and tags come from anonymous
shallow clones under the scratchpad (subjects only) and features from each README's headings
and quick-start lines. Window for "last 24 h": since 2026-12-18 06:00 UTC.

| Repository | Stars / forks (10-26 → today) | Last push | Last 24 h | Noted |
|---|---|---|---|---|
| [feder-cr/git-ai](https://github.com/feder-cr/git-ai) | 988 / 97 → 868 / 93 | 2026-11-22 | none | Tags `v0.4.1`, `v0.4.2` since the last reading (README for 0.4.2 on 2026-11-05: a bounded Postgres pool, DB-first ref writes, refusal of stale non-atomic pushes, a concurrent-writer commit-rate benchmark). Still built on git. Stars down 120. |
| [CarterT27/scion](https://github.com/CarterT27/scion) | 245 / 19 → 367 / 34 | 2026-10-16 (per search) | none | Grew by half with no new commit on its default branch; no tag. |
| [tinyhumansai/openscion](https://github.com/tinyhumansai/openscion) | 119 / 18 → 185 / 25 | 2026-10-27 | none | GPL-3.0: nothing read beyond metadata. 14 open issues. No tag. |
| [bnsd55/openscion](https://github.com/bnsd55/openscion) | 30 / 3 → 30 / 5 | 2026-12-16 | none | **First tag `v0.1.0`.** Default branch last moved 2026-11-29: soak-test classifier, lock waits on reopen, GOAWAY at connection age with safe resend, schema-scoped Postgres opens, a doc stating a land's cost grows with the target directory's size. README now links `stability.md`, `compatibility.md` (which versions work together) and `verify.md` (signed tag, checksums, attestations). |
| [kianaaa19/scionhub](https://github.com/kianaaa19/scionhub) | 0 / 0 | 2026-10-18 | none | Quiet since its single commit. |
| `TheDancingDeveloper-org/graft` | 0 / 0 | 2026-12-18 | 1 commit | `ci: remove nightly schedule triggers`. Tags now up to `v0.1.3`. AGPL-3.0: nothing copied. |
| `stigenai/scion` | 0 / 0 | 2026-12-19 | none on default branch | Apache-2.0. Its README is the "CSG Scion" one first seen under `OpenCSGs/scion`, which no longer answers anonymous reads; tags `v0.1.9`–`v0.1.12`. Since 10-26: parallel tree/commit reads in its git upload-pack, the daemon and cache fail closed when the upstream lacks redaction or auth services. README states OIDC / GitHub OAuth sign-in, organizations, personal namespaces, webhooks to external policy engines, MCP, a git gateway, browse pages, and a benchmark table against git and another implementation on a third project's synthetic workloads (one laptop, medians). |
| **new ≥ 5:** [yuchenZhangTG/graft](https://github.com/yuchenZhangTG/graft) | 24 / 0 | 2026-11-05 | none | Apache-2.0, Rust, created 2026-11-02. Claims writable FUSE workspaces at any commit in under 50 ms regardless of size, an AST / semantic three-way merge, a `graftd` daemon with a remote blob store and server-side merge, SQLite or S3 / GCS + Spanner, and an embedded web UI with code search. No tag; no benchmark method published beyond the claim. |
| `rizaust/open-scion`, `adrianchifor/scn`, `yumaitau/yuma-agent-git` | 4, 3, 0 | 10-14, 10-17, 12-10 | none | Quiet. |

Other search hits created after 2026-10-13 with five stars or more are unrelated to source
control (an Android device-port family and a macOS compatibility layer that share the name).
Zero-star newcomers since 2026-11: a paper-style repository on the post's architecture, an
"AI-DLC" variant, `krisyotam/scion`, `13Mai13/agent-vcs`.

### What it means for Scion

- **Version skew is the next release gap.** One project now ships a tag together with a page
  saying which client and server versions work together. Scion's Phase 9 makes one version of
  every binary (9.1) but says nothing about an old `scn` against a newer `scion-server`.
  Opened as one `idea:` issue.
- **Fast writable workspaces** are the headline of the newest ≥ 5-star project. Scion's first
  step toward that is #295 (`scn mount`, read-only); no new issue.
- **Code search in the web UI** appears in two projects; #298 already proposes it (MCP first).
- **Benchmarks:** no README claims a number on a workload Scion publishes; the cross-project
  table above uses a third project's synthetic suite. #345 stays the plan.
- **Git gateway** is now in two projects; it remains a Scion non-goal (`CLAUDE.md`).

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

## Older than 30 days

- **2026-12-02:** quiet day; no commit, release or README change; our `cargo-deny` still red.
- **2026-12-01:** a second project shipped content search on the server, the shape #298 describes; no new issue.
- **2026-11-30:** many simultaneous checkouts are measured elsewhere, not here; `bench-real` row proposed (#325); weekly table, three projects added.
- **2026-11-29:** quiet day; `cargo-deny` red on `main`, the fix (#305) waiting.
- **2026-11-28:** one project benchmarks on another's published workloads; release packaging keeps spreading; no issue.
- **2026-11-27:** no new direction; claims map to #317, #306, #319 and #274.
- **2026-11-26:** land first, test after: bisect, revert and "newest green `main`" built by one project; CI results per changeset proposed (#319).
- **2026-11-25:** a stated 207 lands/s on a cluster; sustained land throughput row proposed (#317).
- **2026-11-24:** one project caps a principal at half of each shared limit; fair share proposed (#315); weekly table.
- **2026-11-23:** nothing moved; weekly table, Scion's column unchanged since 2026-10-26.
- **2026-11-22:** nothing moved; a read-only mount listed as experimental elsewhere (#295 proposes it).
- **2026-11-21:** lazy writable workspaces (< 50 ms) and syntax-aware merge claimed by the newest project, without data; #295 and #292 cover the first steps.
- **2026-11-20:** signed webhooks on land appeared in one project; proposed (#310).
- **2026-11-19:** test hardening and agent tokens elsewhere; nothing to propose; the backlog of notes PRs named as a risk.
- **2026-11-18:** landing rates per server count and a mid-load failover published elsewhere; two-server land test proposed (#306).
- **2026-11-17:** one project imports from a start commit; proposed (#303).
- **2026-11-16:** one test commit and one mirror fix; land throughput still ahead, indicatively; weekly table.
- **2026-11-15:** quiet day; three projects carry tags, Scion none.
- **2026-11-14:** a new project searches file contents from its web UI; proposed (#298).
- **2026-11-13:** one project kills its server at named points inside a land; 7.10 covers the same ground; no issue.
- **2026-11-12:** virtualized checkout is a headline elsewhere; read-only `scn mount` proposed (#295).
- **2026-11-11:** per-file mutation audits published by one project; noted only.
- **2026-11-10:** four projects have releases; merges beyond diff3 advertised; insert/insert conflict measurement proposed (#292).
- **2026-11-09:** explicit schema migrations proposed (#290); weekly table: three projects ship tags, Scion none.
- **2026-11-08:** audit log rotation, mutation testing and falling statement counts per land elsewhere; no issue.
- **2026-11-07:** protocol transcripts replayed against a previous release, worth revisiting after the first tag; no issue.
- **2026-11-06:** a published single-ref rate of 23–25 lands a second, about half of Scion's on other hardware; first-boot preflight noted.
- **2026-11-05:** two more first releases; a FUSE + copy-on-write workspace claim without a benchmark; no issue.
- **2026-11-04:** secrets off the command line and terminal refusal causes noted; two projects tag releases; no issue.
- **2026-11-03:** nothing new to propose; our CI red since 2026-10-27.
- **2026-11-02:** one release with provenance attestations; weekly table: one project went private, one moved to Postgres only.
- **2026-11-01:** three projects ship a tagged release; build provenance proposed (#281).
- **2026-10-31:** the most active Rust project dropped its single-file store for Postgres alone; no issue.
- **2026-10-30:** one project shipped a land dry run; proposed (#278).
- **2026-10-29:** one project went private and came back under another owner; Postgres adopted by a third project; no issue.
- **2026-10-28:** two readings; one new project with no first screen yet; `cargo-deny` red on `main` since 2026-10-27.
- **2026-10-27:** two readings; one new project leads with a screenshot; post-land bisect proposed (#274).
- **2026-10-26:** search answered; three new zero-star projects; two projects tagged releases with binaries and images, one added a git gateway (non-goal); weekly ahead/behind table: Scion ahead on web UI + HTTP API + MCP over Postgres + S3, behind on daemon tier, release and first-try weight (#265).
- **2026-10-25:** API refused; activity in two projects (tests, CI, one-command onboarding, short ids); no tags.
- **2026-10-24:** search answered, no new projects; one project's release notes per tag and git-gateway work; a public pre-1.0 blocker list noted.
- **2026-10-23:** nine projects new to the notes; demos of many agents on one branch, first cross-implementation benchmark tables; `scn watch` issue (#212).
- **2026-10-22:** counts missing; the most active project focused on operations; graceful-shutdown issue (#179).
- **2026-10-21:** counts missing; a single-node hosting hub with web UI and HTTP API seen; backup/restore issue (#139).
- **2026-10-19:** star counts by search; the most-starred newcomer leads with an animated many-agents banner; link rows and topics noted.
- **2026-10-18:** first reading of three projects; repository topics and description flagged as settings to update.
