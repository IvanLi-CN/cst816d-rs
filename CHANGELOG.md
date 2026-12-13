# Changelog

All notable changes to this crate are documented here. Versions follow SemVer
and every released version is published to crates.io, tagged `vX.Y.Z`, and bound
to the same source commit. See `docs/semver-governance.md` for the impact
classification used when deciding the next version.

## [0.1.1] - 2026-12-13

### Notes

- No public API change. This version exercises the Trusted Publishing release
  path end to end: OIDC token exchange, `cargo publish`, the `vX.Y.Z` tag, and
  the GitHub Release bound to the same source commit.

## [0.1.0] - 2026-12-13

### Added

- `Cst816d` register access for the CST816D at I2C address `0x15`: probe, touch
  header read, single- and multi-byte register I/O.
- `logic` decoding of the six-byte touch header, `Gesture` naming, vertical
  gesture direction, and orientation-aware coordinate mapping that rejects
  out-of-range points instead of clamping.
- `state::TouchState` IRQ-gated polling state machine with failure backoff and
  contact edge tracking, so a stuck-low IRQ does not become a phantom press.
- `panel::Tca6408a` helper for the `TP_RESET`, `RES`, and `CS` expander lines.
- `async` feature switching the whole IO surface to `embedded-hal-async`.
- `defmt` feature deriving `defmt::Format` for the public data types.
