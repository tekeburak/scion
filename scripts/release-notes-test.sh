#!/bin/sh
# scripts/release-notes over a fixture history: the expected notes, and a
# failure for a phase number the roadmap does not have.
#
#   sh scripts/release-notes-test.sh
set -eu

notes=$(cd "$(dirname "$0")" && pwd)/release-notes
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cd "$dir"
git init -q -b main .
git config user.name test
git config user.email test@example.com

commit() {
  git commit -q --allow-empty -m "$1"
}

mkdir docs
cat >docs/ROADMAP.md <<'EOF'
| Phase | Scope | Status |
|---|---|---|
| 1 | Data model | done |
| 1 | Stores | done |
| 3 | Server + `scn` | done |
| 2 | Derived data | in progress |
EOF
git add docs
commit "Phase 1.1: the first release's step (#1)"
git tag v0.1.0
commit "Phase 2.1: skip lists (#4)"
commit "docs: left out (#5)"
commit "Phase 1.2: Postgres store (#6)"
commit "fix: refuse an empty path (#7)"
commit "Phase 3.1: \`scn clone\`, with a pushed commit"
commit "deps: take the fixed zstd (#9)"
commit "ci: left out too (#10)"

sh "$notes" v0.1.0 main >got
cat >want <<'EOF'
## Data model; Stores

- Postgres store ([#6](https://github.com/tekeburak/scion/pull/6))

## Server + `scn`

- `scn clone`, with a pushed commit

## Derived data

- skip lists ([#4](https://github.com/tekeburak/scion/pull/4))

## Fixes

- refuse an empty path ([#7](https://github.com/tekeburak/scion/pull/7))

## Dependencies

- take the fixed zstd ([#9](https://github.com/tekeburak/scion/pull/9))
EOF
diff -u want got

commit "Phase 7.1: a phase the table lacks (#11)"
if sh "$notes" v0.1.0 main >/dev/null 2>err; then
  echo "an unknown phase number was accepted" >&2
  exit 1
fi
grep -q 'names phase 7, which docs/ROADMAP.md does not have' err

if sh "$notes" v9.9.9 main >/dev/null 2>err; then
  echo "an unknown ref was accepted" >&2
  exit 1
fi
grep -q 'no commit v9.9.9' err
echo "release-notes: ok"
