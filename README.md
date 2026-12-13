# cst816d

`no_std` driver for the Hynitron CST816D self-capacitance touch controller.

[![Rust CI](https://github.com/IvanLi-CN/cst816d-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/IvanLi-CN/cst816d-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/cst816d.svg)](https://crates.io/crates/cst816d)
[![docs.rs](https://docs.rs/cst816d/badge.svg)](https://docs.rs/cst816d)

The device lives on I2C at 7-bit address `0x15` and reports a six-byte touch
header (`0x01..=0x06`: gesture, finger count, X/Y low and high bytes) plus an
active IRQ line. The driver targets `embedded-hal` 1.0 and owns no pins, delays,
or display hardware, so the same code runs on a microcontroller and on host
unit tests.

## Documentation

| Document | Contents |
| --- | --- |
| [`CONTEXT.md`](https://github.com/IvanLi-CN/cst816d-rs/blob/main/CONTEXT.md) | Project vocabulary, including the release terms. |
| [`docs/`](https://github.com/IvanLi-CN/cst816d-rs/blob/main/docs/README.md) | Release contract, SemVer governance, and templates. |

## Blocking and async

One API, two builds. The default build takes an `embedded_hal::i2c::I2c` bus;
the `async` feature takes an `embedded_hal_async::i2c::I2c` bus and turns every
IO method into an `async fn`. Names, types, and the pure logic are unchanged, so
migration means adding `.await`.

| Feature | Bus trait | `read_touch` |
| --- | --- | --- |
| (default) | `embedded_hal::i2c::I2c` | `fn read_touch(&mut self) -> Result<..>` |
| `async` | `embedded_hal_async::i2c::I2c` | `async fn read_touch(&mut self) -> Result<..>` |
| `defmt` | — | adds `defmt::Format` derives |

```toml
cst816d = { version = "0.1", features = ["async", "defmt"] }
```

The two IO flavours are mutually exclusive because the impl block is selected by
`#[cfg(feature = "async")]`; enabling `async` on a driver crate therefore flips
it for the whole graph.

## Modules

| Module | Contents |
| --- | --- |
| `io` | `Cst816d` register access: probe, touch header read, single/multi-byte register I/O. |
| `logic` | `TouchSnapshot` decoding, `Gesture` mapping, vertical gesture direction, coordinate mapping for each panel `Orientation`. |
| `state` | IRQ-gated polling state machine (`Poll`, `Phase`) and contact edge tracking (`TouchState`). |
| `panel` | TCA6408A expander that drives `TP_RESET`, `RES`, and `CS` on the front-panel glass. |
| `regs` | Register addresses and field masks from the datasheet. |

## Usage

```rust,ignore
use cst816d::{Config, Cst816d, Poll, TouchState};

let mut touch = Cst816d::new(i2c, Config::default());
let mut state = TouchState::new();

if state.poll(ctp_irq.is_low()) == Poll::Read {
    match touch.read_touch() {          // `.await` under the `async` feature
        Ok(snapshot) => {
            let pressed = state.report(snapshot);
            // `pressed` is the false->true contact edge.
        }
        Err(_) => state.read_failed(),
    }
}
```

Release reports raise IRQ too: a report with `finger_count == 0` means the
finger lifted. Treating IRQ level alone as "touched" produces phantom presses on
a stuck-low line, which `TouchState` avoids by tracking contact transitions.

## Coordinate mapping

`logic::map_touch` takes the panel `Orientation` and UI bounds rather than
hardcoding a panel size, so it stays usable if the glass or the UI resolution
changes. Points that fit neither the native nor the legacy ordering are rejected
instead of clamped.

## Driver vs. UI boundary

This crate owns register access, touch decoding, the IRQ-gated poll state
machine, and raw-to-panel coordinate mapping. It deliberately does not own
gesture routing, hit testing, menus, or page state; those belong to the
consuming firmware so the driver stays reusable across panels.

## Development

```bash
cargo test                          # blocking build
cargo test --features async         # async build
cargo test --all-features           # includes defmt derives and doc tests
cargo clippy --all-targets --all-features -- -D warnings
cargo build --target thumbv7em-none-eabihf --no-default-features
python3 scripts/check_quality_gates.py
```

`lefthook install` wires the pre-commit `fmt`/`clippy` hooks.

## Release

Manual, target-only, PR-gated. See [`docs/release.md`](https://github.com/IvanLi-CN/cst816d-rs/blob/main/docs/release.md) for the
dispatch contract, the bootstrap exception for the first crates.io version, and
recovery rules.

## Datasheet

Vendor documentation lives in the
[mains-aegis](https://github.com/IvanLi-CN/mains-aegis) repository under
`docs/datasheets/CST816D/`.

## License

MIT OR Apache-2.0.
