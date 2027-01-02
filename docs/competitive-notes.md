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

## Older than 30 days

- **2026-10-26:** search answered; three new zero-star projects; two projects tagged releases with binaries and images, one added a git gateway (non-goal); weekly ahead/behind table: Scion ahead on web UI + HTTP API + MCP over Postgres + S3, behind on daemon tier, release and first-try weight (#265).
- **2026-10-25:** API refused; activity in two projects (tests, CI, one-command onboarding, short ids); no tags.
- **2026-10-24:** search answered, no new projects; one project's release notes per tag and git-gateway work; a public pre-1.0 blocker list noted.
- **2026-10-23:** nine projects new to the notes; demos of many agents on one branch, first cross-implementation benchmark tables; `scn watch` issue (#212).
- **2026-10-22:** counts missing; the most active project focused on operations; graceful-shutdown issue (#179).
- **2026-10-21:** counts missing; a single-node hosting hub with web UI and HTTP API seen; backup/restore issue (#139).
- **2026-10-19:** star counts by search; the most-starred newcomer leads with an animated many-agents banner; link rows and topics noted.
- **2026-10-18:** first reading of three projects; repository topics and description flagged as settings to update.
