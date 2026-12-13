# Documentation

| Document | Contents |
| --- | --- |
| [`release.md`](release.md) | Release contract: dispatch inputs, stage verification, the bootstrap exception for the first crates.io version, recovery rules, and the branch-protection alignment command. |
| [`semver-governance.md`](semver-governance.md) | How a change maps to `patch`/`minor`/`major`, what counts as breaking for this crate, and where the optional impact record goes. |
| [`templates/version-impact-record.example.json`](templates/version-impact-record.example.json) | Shape of an optional compatibility record, used only when an owner asks for an explicit impact assessment. |

Release entry point: [`.github/workflows/release.yml`](../.github/workflows/release.yml)
(`workflow_dispatch` only). The version bump itself is a normal PR.

Project vocabulary, including the release terms, is in [`../CONTEXT.md`](../CONTEXT.md).
