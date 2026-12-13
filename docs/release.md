# Release contract

Manual version release delivery with a single owner-supplied SemVer target. The
workflow resolves that target against the trusted crates.io baseline, verifies
the exact source commit, publishes one package, and binds tag + GitHub Release to
that same commit.

## Inputs

`Release` is `workflow_dispatch` only. It takes two inputs:

| Input | Meaning |
| --- | --- |
| `version` | `patch`, `minor`, `major`, `auto`, or an exact `X.Y.Z` |
| `source_sha` | Commit on `main` to release. Empty means the current `main` HEAD. |

`version` is the only version input. There is no separate mode, channel, or
impact field: symbolic and exact targets are two branches of the same field.

| Target | Resolves to |
| --- | --- |
| `auto` | The version already committed in `Cargo.toml`. This is the normal path once the bump PR has merged. |
| `patch` / `minor` / `major` | One step above the trusted crates.io baseline. Fails when the result differs from `Cargo.toml`. |
| `X.Y.Z` | That exact version, checked against the baseline and `Cargo.toml`. |

## Why the bump lives in a PR

`main` is PR-only. The release workflow never writes to `main` and never edits
`Cargo.toml`, so the version bump must already be merged before dispatch:

1. Open a normal PR that bumps `Cargo.toml` and `CHANGELOG.md`.
2. Merge it once the required checks pass.
3. Dispatch `Release` with the matching target.

If the resolved version does not equal the `Cargo.toml` version at the source
commit, `preflight` fails with an explicit message instead of guessing.

## Stages

| Job | Verifies |
| --- | --- |
| `resolve` | Source is an ancestor of `main`; target resolves to a version greater than the published baseline; the version is not already published |
| `preflight` | `Cargo.toml` carries the resolved version; every required check passed on the exact source commit; `cargo package --locked` succeeds |
| `publish` | `cargo publish --locked` through OIDC; crates.io then reports the version as visible and not yanked |
| `finalize` | Tag `vX.Y.Z` points at the source commit; GitHub Release uses the same tag |

The three public surfaces — crates.io package, Git tag, GitHub Release — must all
bind the same source SHA. A tag that already points at a different commit fails
the run instead of being moved.

`finalize` creates the tag through the GitHub Releases API rather than by
pushing a ref. `GITHUB_TOKEN` cannot push a tag whose commit tree differs from
the default branch in `.github/workflows`, which is exactly the case for a
release commit that predates later workflow changes. The API call still binds
the tag and the Release to the same source SHA, and an existing tag that points
elsewhere still fails the run.

### Workflow-file limitation

`GITHUB_TOKEN` may not create a ref, and may not create a Release, for a commit
whose `.github/workflows` tree differs from the default branch. A release of
the current `main` head never hits this, because the trees match. Recovering an
older commit does: the release commit predates whatever workflow edits landed
afterwards.

For that case, create the tag by hand at the release source, then re-run the
workflow so `finalize` only creates the Release:

```bash
git tag -a "v$VERSION" "$SOURCE_SHA" -m "cst816d $VERSION"
git push origin "v$VERSION"
```

This is the only step that needs owner credentials; publishing still goes
through Trusted Publishing.

## Bootstrap exception

Trusted Publishing requires the crate to exist, so the very first version cannot
use OIDC:

1. From a verified `main` commit, publish `0.1.0` once with a minimal,
   short-lived crates.io API token.
2. Confirm `https://crates.io/api/v1/crates/cst816d/0.1.0` is visible.
3. Revoke the token immediately and configure the GitHub Trusted Publisher for
   this repository.
4. Use the workflow for every later version.

Do not keep a long-lived `CARGO_REGISTRY_TOKEN` secret as a fallback.

### Bootstrap status

Completed for `0.1.0` on 2026-12-13: the crate was published once with a
`publish-new` token restricted to the `cst816d` crate, the token was revoked
immediately after, and the Trusted Publisher for `IvanLi-CN/cst816d-rs` /
`release.yml` with an empty environment is configured. The repository holds no
crates.io secret. Every later version goes through `Release`; do not repeat the
bootstrap.

## Recovery

Versions are immutable. Re-running the workflow for an already published version
must not republish:

- If the crate version exists but the tag or Release is missing, re-dispatch the
  same target. `resolve` reports `published=true`, `publish` is skipped, and
  `finalize` creates the missing surface at the same source SHA.
- If the tag points at another commit, or the surfaces disagree on the source,
  stop and resolve by hand.
- A recovery run still verifies the source commit, the manifest version, and the
  required checks; only the publish step is skipped.

## Failure notification

Not configured. The repository has no approved notification transport, so
failures are visible through the Actions run and the required check state only.
Adding a transport requires an explicit owner decision recorded in this file.

## Verification status

The whole pipeline has run unattended against the published version. Two runs
together cover every stage:

- The first `0.1.1` run published through Trusted Publishing — the OIDC
  exchange, no token and no secret — and then failed in `finalize`, because its
  release commit predated the workflow fixes that followed it.
- A later `0.1.1` run at `223375f` used the default branch head as its source.
  `resolve` reported `published=true`, `publish` was skipped, and `finalize`
  created the tag and the Release by itself.

Surfaces: crates.io `0.1.1`, tag `v0.1.1` at `223375f`, Release `v0.1.1`.

The second run also exercises the recovery path above: a published version with
missing surfaces acquires them without a republish.

Each run exposed real defects — a missing git identity, an unreachable recovery
branch, an implicit `success()` that skipped `finalize`, a `GH_TOKEN` that was
never passed, and an absent tag mistaken for an existing one. All are fixed; the
one limit that remains is the platform restriction below.

## Quality gates

`.github/quality-gates.json` declares the required checks and the PR-only,
signed-commit policy. `python3 scripts/check_quality_gates.py` fails when the
declaration and `.github/workflows/ci.yml` drift apart.

## Branch protection alignment

Every CI run validates the checked-in declaration against the workflow job names:

```bash
python3 scripts/check_quality_gates.py --allow-unchecked-branch-protection
```

During an alignment pass, supply the live GitHub state so the branch protection
and required-check surfaces are compared too:

```bash
gh api repos/IvanLi-CN/cst816d-rs/branches/main/protection > /tmp/branch-protection.json
gh api repos/IvanLi-CN/cst816d-rs/branches/main/protection/required_status_checks \
  --jq '{required_checks: .contexts}' > /tmp/required-checks.json
python3 scripts/check_quality_gates.py \
  --github-branch-protection-file /tmp/branch-protection.json \
  --github-required-checks-file /tmp/required-checks.json
```
