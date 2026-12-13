# CST816D Touch Controller Driver

This crate provides a `no_std`, `embedded-hal` 1.0 driver for the Hynitron
CST816D self-capacitive touch controller. It stops before rendering and hit
testing: the driver reports raw touch data plus coordinates mapped into the UI's
orientation, and the application owns layout and interaction.

## Language

**Touch snapshot**:
One read of the six-byte header at `0x01..=0x06`: gesture, finger count, event
code, X and Y.
_Avoid_: touch event, touch packet

**Contact**:
A snapshot whose `finger_count` is greater than zero. The IRQ line is a wake
signal, not contact state.
_Avoid_: pressed, touched, active

**IRQ gate**:
The `state` module's rule that reads the controller at most once per asserted
interrupt window and backs off after a failed read.
_Avoid_: polling loop, sampling rate

**Orientation**:
The UI's mapping from controller axes to screen axes, one of four rotations.
_Avoid_: rotation, transform, flip

**Driver mode**:
Whether the crate was compiled against `embedded_hal::i2c::I2c` (default) or
`embedded_hal_async::i2c::I2c` (`async` feature). Method names are identical in
both modes.
_Avoid_: blocking mode, runtime flag

## Release Language

**Release target**:
The single owner-supplied SemVer value: `patch`, `minor`, `major`, `auto`, or an
exact `X.Y.Z`. The workflow resolves it against the trusted baseline; the owner
does not precompute it.
_Avoid_: next version, bump level, release size

**Release source**:
The verified `main` commit a version is built from, identified by its immutable
SHA.
_Avoid_: current main, HEAD, latest

**Release unit**:
One crate version together with its `vX.Y.Z` tag and GitHub Release, all bound to
one release source.
_Avoid_: publish, tag, deployment

**Trusted baseline**:
The highest published stable crates.io version, read at dispatch time. Versions
are never derived from git history or the checked-in `Cargo.toml` alone.
_Avoid_: last release, local version, changelog version

## Where the contract lives

| Question | Document |
| --- | --- |
| How do I release, and what does each stage verify? | [`docs/release.md`](docs/release.md) |
| Does this change need a major bump? | [`docs/semver-governance.md`](docs/semver-governance.md) |
| Which checks must pass before merge? | [`.github/quality-gates.json`](.github/quality-gates.json) |
| What does the driver expose? | [`README.md`](README.md) |
