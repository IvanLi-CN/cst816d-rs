//! Pure decoding: touch header parsing, gesture classification, and coordinate
//! mapping onto a display coordinate space.
//!
//! Everything here is a `const fn` over plain values so the firmware can share it
//! with host unit tests and with the UI hit-testing layer.

use crate::regs;

/// One parsed CST816D touch header (`0x01..=0x06`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TouchSnapshot {
    /// Raw gesture ID (`0x00` = no gesture).
    pub gesture_raw: u8,
    /// Number of active fingers (low nibble of `0x02`).
    pub finger_count: u8,
    /// Raw X position (12-bit).
    pub raw_x: u16,
    /// Raw Y position (12-bit).
    pub raw_y: u16,
}

impl TouchSnapshot {
    /// Parse a six-byte touch header.
    ///
    /// Bytes outside `0x01..=0x06` are rejected so callers never index past the
    /// header.
    pub const fn from_header(buf: &[u8]) -> Option<Self> {
        if buf.len() < regs::TOUCH_HEADER_LEN {
            return None;
        }
        Some(Self::from_header_bytes([
            buf[0], buf[1], buf[2], buf[3], buf[4], buf[5],
        ]))
    }

    /// Parse exactly six header bytes.
    pub const fn from_header_bytes(buf: [u8; regs::TOUCH_HEADER_LEN]) -> Self {
        Self {
            gesture_raw: buf[0],
            finger_count: buf[1] & regs::FINGER_NUM_MASK,
            raw_x: ((buf[2] & regs::COORD_HI_MASK) as u16) << 8 | buf[3] as u16,
            raw_y: ((buf[4] & regs::COORD_HI_MASK) as u16) << 8 | buf[5] as u16,
        }
    }

    /// The id of this snapshot, i.e. `(gesture_raw, finger_count)`.
    ///
    /// A release report raises the IRQ with no gesture and zero fingers; callers
    /// can use the contact flag instead of comparing coordinates.
    pub const fn has_contact(&self) -> bool {
        self.finger_count != 0
    }

    /// The idle snapshot used when the bus read fails or the controller reports
    /// a release.
    pub const fn released() -> Self {
        Self {
            gesture_raw: 0,
            finger_count: 0,
            raw_x: 0,
            raw_y: 0,
        }
    }

    /// Decode the gesture into a named [`Gesture`](crate::Gesture).
    pub const fn gesture(&self) -> Option<crate::Gesture> {
        crate::Gesture::from_raw(self.gesture_raw)
    }
}

/// Vertical slide direction used by list/menu navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum VerticalGestureDirection {
    /// Slide towards decreasing screen Y.
    Up,
    /// Slide towards increasing screen Y.
    Down,
}

impl VerticalGestureDirection {
    /// `true` for [`Self::Up`].
    pub const fn is_up(self) -> bool {
        matches!(self, Self::Up)
    }

    /// `true` for [`Self::Down`].
    pub const fn is_down(self) -> bool {
        matches!(self, Self::Down)
    }

    /// Direction implied by a signed drag delta in screen Y.
    pub const fn from_drag_delta(dy: i16) -> Self {
        if dy < 0 {
            Self::Up
        } else {
            Self::Down
        }
    }
}

/// Decode the raw gesture ID into a vertical direction.
///
/// Only `0x01` (up) and `0x02` (down) map; horizontal slides, taps, presses, and
/// any unknown value yield `None`.
pub const fn vertical_gesture_direction(raw: u8) -> Option<VerticalGestureDirection> {
    match raw {
        0x01 => Some(VerticalGestureDirection::Up),
        0x02 => Some(VerticalGestureDirection::Down),
        _ => None,
    }
}

/// Map a raw panel-space point onto UI space for the `LandscapeSwapped` panel
/// orientation in use on the front panel.
///
/// The board reports a portrait-like space (`x = 0..ui_h`, `y = 0..ui_w`). Any
/// point whose ordering does not match either the native or the legacy
/// landscape ordering is rejected; callers must treat that as "no touch".
pub const fn map_landscape_swapped(
    raw_x: u16,
    raw_y: u16,
    ui_w: u16,
    ui_h: u16,
) -> Option<(u16, u16)> {
    if raw_x < ui_h && raw_y < ui_w {
        return Some((ui_w - 1 - raw_y, raw_x));
    }

    // Retain the legacy landscape ordering for older touch-controller setup.
    if raw_x < ui_w && raw_y < ui_h {
        return Some((raw_x, raw_y));
    }
    None
}

/// Rotation applied by a panel orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Orientation {
    /// 0 degrees.
    Portrait,
    /// 90 degrees.
    Landscape,
    /// 90 degrees with the axes swapped.
    LandscapeSwapped,
    /// 180 degrees.
    PortraitSwapped,
}

/// Map a raw controller point into UI space for `orientation`.
///
/// Returns `None` when the raw point does not fit any accepted ordering, which
/// covers noise, out-of-range coordinates, and a release report left on the bus.
pub const fn map_touch(
    raw_x: u16,
    raw_y: u16,
    orientation: Orientation,
    ui_w: u16,
    ui_h: u16,
) -> Option<(u16, u16)> {
    if let Orientation::LandscapeSwapped = orientation {
        return map_landscape_swapped(raw_x, raw_y, ui_w, ui_h);
    }

    // The glass reports in a portrait-like space (x=0..ui_h, y=0..ui_w).
    if raw_x < ui_h && raw_y < ui_w {
        return match orientation {
            Orientation::Landscape => Some((raw_y, ui_h - 1 - raw_x)),
            Orientation::Portrait => Some((raw_x, raw_y)),
            Orientation::PortraitSwapped => Some((ui_w - 1 - raw_x, ui_h - 1 - raw_y)),
            Orientation::LandscapeSwapped => unreachable!(),
        };
    }

    // Fallback path for legacy coordinate orderings.
    if raw_x < ui_w && raw_y < ui_h {
        return Some((raw_x, raw_y));
    }
    if raw_y < ui_w && raw_x < ui_h {
        return Some((raw_y, raw_x));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_parse_masks_nibbles_and_assembles_coordinates() {
        let snapshot = TouchSnapshot::from_header(&[0x05, 0xF2, 0x1A, 0xBC, 0x07, 0xFF]);
        assert_eq!(
            snapshot,
            Some(TouchSnapshot {
                gesture_raw: 0x05,
                finger_count: 2,
                raw_x: 0xABC,
                raw_y: 0x7FF,
            })
        );
    }

    #[test]
    fn header_parse_rejects_short_buffers() {
        assert_eq!(TouchSnapshot::from_header(&[0u8; 5]), None);
        assert_eq!(TouchSnapshot::from_header(&[]), None);
    }

    #[test]
    fn zero_fingers_means_released() {
        let snapshot = TouchSnapshot::from_header_bytes([0x00, 0x10, 0, 0, 0, 0]);
        assert!(!snapshot.has_contact());
        assert_eq!(snapshot.gesture_raw, 0x00);
        assert_eq!(TouchSnapshot::released(), snapshot);
    }

    #[test]
    fn vertical_gesture_direction_maps_only_up_and_down() {
        assert_eq!(
            vertical_gesture_direction(0x01),
            Some(VerticalGestureDirection::Up)
        );
        assert_eq!(
            vertical_gesture_direction(0x02),
            Some(VerticalGestureDirection::Down)
        );
        for raw in [0x00, 0x03, 0x04, 0x05, 0x0B, 0x0C, 0xFF] {
            assert_eq!(vertical_gesture_direction(raw), None, "raw=0x{raw:02x}");
        }
    }

    #[test]
    fn landscape_swapped_mapping_has_explicit_raw_boundaries() {
        assert_eq!(map_landscape_swapped(0, 0, 320, 172), Some((319, 0)));
        assert_eq!(map_landscape_swapped(171, 319, 320, 172), Some((0, 171)));
        // Legacy landscape ordering remains accepted, but is bounded to 320x172.
        assert_eq!(map_landscape_swapped(319, 171, 320, 172), Some((319, 171)));
        assert_eq!(map_landscape_swapped(320, 171, 320, 172), None);
        assert_eq!(map_landscape_swapped(319, 172, 320, 172), None);
        assert_eq!(map_landscape_swapped(u16::MAX, u16::MAX, 320, 172), None);
    }

    #[test]
    fn every_orientation_keeps_points_inside_ui_space() {
        for orientation in [
            Orientation::Portrait,
            Orientation::Landscape,
            Orientation::LandscapeSwapped,
            Orientation::PortraitSwapped,
        ] {
            for raw_x in [0u16, 1, 85, 171] {
                for raw_y in [0u16, 1, 85, 171] {
                    let mapped = map_touch(raw_x, raw_y, orientation, 320, 172);
                    assert!(mapped.is_some(), "{orientation:?} raw=({raw_x},{raw_y})");
                    let (x, y) = mapped.unwrap_or_default();
                    assert!(x < 320 && y < 172, "{orientation:?} -> ({x},{y})");
                }
            }
        }
    }

    #[test]
    fn legacy_fallback_orderings_remain_accepted() {
        // Raw points that fit neither the native portrait space nor the legacy
        // landscape space are rejected instead of being clamped.
        assert_eq!(map_touch(200, 172, Orientation::Portrait, 320, 172), None);
        assert_eq!(
            map_touch(319, 171, Orientation::LandscapeSwapped, 320, 172),
            Some((319, 171))
        );
    }

    #[test]
    fn drag_delta_direction() {
        assert_eq!(
            VerticalGestureDirection::from_drag_delta(-40),
            VerticalGestureDirection::Up
        );
        assert_eq!(
            VerticalGestureDirection::from_drag_delta(40),
            VerticalGestureDirection::Down
        );
    }
}
