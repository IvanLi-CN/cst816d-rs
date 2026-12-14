# SemVer change governance

Optional compatibility classification for changes that may alter the public API
or a persistent contract. It answers "how incompatible is this change", not
"which version do I release": the release target stays an explicit owner input.

## Classification

| Impact | Public API | Persistent state |
| --- | --- | --- |
| `patch` | Non-breaking: no item removed or narrowed, no new required bounds | State written now is readable by all supported earlier versions in the same Minor |
| `minor` | Additive only: new items, new optional feature flags, relaxed bounds | Candidate reads supported earlier-Minor state; earlier Minors need not read newly written state |
| `major` | Breaking: removed or renamed items, changed signatures, changed semantics, new required trait bounds | Support is limited to the immediately preceding Major |

Judge API and state separately. A crate that keeps no persistent state marks
`persistent_state.applicable = false` and does not infer API impact from that.

## Withdrawn releases

A version is yanked when its published surface was wrong rather than superseded.
A yanked version keeps working for lockfiles that already select it, but it is
not the baseline any more, and its surface stops constraining the next release:
removing an item that only a withdrawn version exposed is a `patch`.

`CHANGELOG.md` records the withdrawal under the version that removes the
surface, naming what moved out and why.

## Where it is recorded

Classification is optional and not required per PR. When a change is genuinely
ambiguous, or when the release notes need to justify a `major` jump, record it
with `docs/templates/version-impact-record.example.json` and reference the record
from the PR description. The record carries `planned`, `current`, and `verified`
conclusions plus evidence.

A record is not a release target, not a required check, and not release
eligibility. `Release` reads only its `version` input and the trusted crates.io
baseline; it does not aggregate impact records.

## How it interacts with the release target

- The maintainer picks `patch`, `minor`, `major`, or an exact version.
- The classification should agree with that choice; a mismatch is a review
  finding, not an automated gate.
- Nothing in CI derives a version number from the classification.

## Reclassification

Re-classify when the compatibility scope changes: a new public surface, a new
state reader, or a narrowed supported range invalidates an earlier conclusion.
Keep the earlier `planned` entry and update `current`/`verified` rather than
overwriting history.
