# Changelog

All notable changes to this crate are documented here. Versions follow SemVer
and every released version is published to crates.io, tagged `vX.Y.Z`, and bound
to the same source commit. See `docs/semver-governance.md` for the impact
classification used when deciding the next version.

## [0.1.2] - 2026-12-14

### Removed

- The `panel` module: `panel::Tca6408a`, `panel::TCA6408A_ADDR`,
  `panel::reg`, `panel::bit`, `panel::DRIVEN_OUTPUTS`, and
  `panel::RELEASED_OUTPUT`. It drove a second chip (the TCA6408A port
  expander) and the front-panel wiring between it and the touch controller, so
  the crate exposed board layout instead of the CST816D. Reset and panel power
  sequencing belong to the board code that owns those lines.

### Withdrawn

- `0.1.0` and `0.1.1` are yanked. Both shipped `panel`, which contradicted the
  scope this crate states and made the driver unusable outside one board.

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
