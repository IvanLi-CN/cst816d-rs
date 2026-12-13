//! CST816D self-capacitance touch controller driver.
//!
//! The CST816D (Hynitron) is a single-point/limited two-point capacitive touch
//! controller with a gesture engine. It lives on I2C (7-bit address `0x15`) and
//! raises an active IRQ line when a touch or gesture is pending.
//!
//! The driver leaves `RST` and `IRQ` routing to the board: on the Mains Aegis
//! front panel both are shared with the display path, and [`panel`] covers the
//! expander that drives them.
//!
//! The driver splits into small, testable pieces:
//!
//! - [`io`]: register access over a [`I2c`](embedded_hal::i2c::I2c) bus.
//! - [`logic`]: pure gesture/coordinate decoding helpers.
//! - [`state`]: IRQ gated polling state machine and contact tracking.
//! - [`panel`]: the TCA6408A expander that drives `TP_RESET`, `RES`, and `CS`.
//!
//! Two I2C flavours share one API:
//!
//! - default build: blocking, over [`embedded_hal::i2c::I2c`].
//! - `async` feature: over [`embedded_hal_async::i2c::I2c`], with every IO
//!   method becoming `async fn`. Construction, [`Config`], the pure decoding in
//!   [`logic`], and the [`state`] machine are identical in both builds.
//!
//! Only one flavour is compiled at a time, so a crate that enables `async`
//! disables the blocking API for its whole dependency graph.
//!
//! ```
//! use cst816d::{Config, Cst816d};
//!
//! # fn main() {}
//! # #[cfg(not(feature = "async"))]
//! # fn example<I: embedded_hal::i2c::I2c>(i2c: I) -> Result<(), I::Error> {
//! let mut touch = Cst816d::new(i2c, Config::default());
//! let snapshot = touch.read_touch()?;
//! let _pressed = snapshot.has_contact();
//! # Ok(())
//! # }
//!
//! # #[cfg(feature = "async")]
//! # async fn example_async<I: embedded_hal_async::i2c::I2c>(i2c: I) -> Result<(), I::Error> {
//! let mut touch = Cst816d::new(i2c, Config::default());
//! let snapshot = touch.read_touch().await?;
//! let _pressed = snapshot.has_contact();
//! # Ok(())
//! # }
//! ```
//!
//! [`I2c`](embedded_hal::i2c::I2c) implementations come straight from the HAL of
//! the target, so the same driver works on ESP32-S3, STM32, RP2040, and host
//! mocks.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(test)]
extern crate std;

#[cfg(feature = "defmt")]
use defmt::Format;

/// Touch controller driver.
pub mod io;
/// Pure gesture and coordinate decoding.
pub mod logic;
/// TCA6408A panel slow-control path shared with the touch controller.
pub mod panel;
/// Device register map.
pub mod regs;
/// IRQ gated polling state machine.
pub mod state;

pub use io::{Config, Cst816d};
pub use logic::{Orientation, TouchSnapshot, VerticalGestureDirection};
pub use state::{Phase, Poll, TouchState};

/// I2C address of the controller (0x2A write / 0x2B read on the wire).
pub const ADDRESS: u8 = regs::ADDR;

/// Lowest SCL the controller supports (datasheet section 7.6b).
pub const MIN_I2C_HZ: u32 = 10_000;

/// Highest SCL the controller supports (datasheet section 7.6b).
pub const MAX_I2C_HZ: u32 = 400_000;

/// A gesture reported by the controller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(Format))]
pub enum Gesture {
    /// Slide up on the panel.
    Up,
    /// Slide down on the panel.
    Down,
    /// Slide left on the panel.
    Left,
    /// Slide right on the panel.
    Right,
    /// Single tap / click.
    SingleTap,
    /// Double tap / click.
    DoubleTap,
    /// Long press.
    LongPress,
    /// A non-zero raw gesture value without a named mapping.
    Other(u8),
}

impl Gesture {
    /// Decode a raw gesture byte (`0x00` means "no gesture").
    pub const fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0x00 => None,
            0x01 => Some(Self::Up),
            0x02 => Some(Self::Down),
            0x03 => Some(Self::Left),
            0x04 => Some(Self::Right),
            0x05 => Some(Self::SingleTap),
            0x0B => Some(Self::DoubleTap),
            0x0C => Some(Self::LongPress),
            other => Some(Self::Other(other)),
        }
    }

    /// Raw register value for this gesture.
    pub const fn raw(self) -> u8 {
        match self {
            Self::Up => 0x01,
            Self::Down => 0x02,
            Self::Left => 0x03,
            Self::Right => 0x04,
            Self::SingleTap => 0x05,
            Self::DoubleTap => 0x0B,
            Self::LongPress => 0x0C,
            Self::Other(raw) => raw,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gesture_names_round_trip_through_raw_values() {
        for raw in [0x00u8, 0x01, 0x02, 0x03, 0x04, 0x05, 0x0B, 0x0C, 0x20, 0xFF] {
            match Gesture::from_raw(raw) {
                None => assert_eq!(raw, 0),
                Some(gesture) => assert_eq!(gesture.raw(), raw),
            }
        }
    }

    #[test]
    fn gesture_names_match_datasheet_codes() {
        assert_eq!(Gesture::from_raw(0x01), Some(Gesture::Up));
        assert_eq!(Gesture::from_raw(0x02), Some(Gesture::Down));
        assert_eq!(Gesture::from_raw(0x03), Some(Gesture::Left));
        assert_eq!(Gesture::from_raw(0x04), Some(Gesture::Right));
        assert_eq!(Gesture::from_raw(0x05), Some(Gesture::SingleTap));
        assert_eq!(Gesture::from_raw(0x0B), Some(Gesture::DoubleTap));
        assert_eq!(Gesture::from_raw(0x0C), Some(Gesture::LongPress));
        assert_eq!(Gesture::from_raw(0x07), Some(Gesture::Other(0x07)));
        assert_eq!(Gesture::from_raw(0x00), None);
    }
}
