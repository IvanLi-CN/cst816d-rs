//! CST816D register map (datasheet V1.3, section 7.6 / register description).

/// 7-bit I2C address of the controller.
pub const ADDR: u8 = 0x15;

/// Gesture ID.
pub const REG_GESTURE_ID: u8 = 0x01;
/// Finger number (low nibble = number of active fingers).
pub const REG_FINGER_NUM: u8 = 0x02;
/// X high byte; only the low nibble carries coordinate bits 11..8.
pub const REG_X_HI: u8 = 0x03;
/// X low byte.
pub const REG_X_LO: u8 = 0x04;
/// Y high byte; only the low nibble carries coordinate bits 11..8.
pub const REG_Y_HI: u8 = 0x05;
/// Y low byte.
pub const REG_Y_LO: u8 = 0x06;

/// First byte of the contiguous touch header (`0x01..=0x06`).
pub const TOUCH_HEADER_START: u8 = REG_GESTURE_ID;
/// Length of the contiguous touch header.
pub const TOUCH_HEADER_LEN: usize = 6;

/// Bit mask that selects the finger count from [`REG_FINGER_NUM`].
pub const FINGER_NUM_MASK: u8 = 0x0F;

/// Bit mask that selects the coordinate nibble from [`REG_X_HI`] / [`REG_Y_HI`].
pub const COORD_HI_MASK: u8 = 0x0F;

/// Width of the coordinate field in bits (12-bit position resolution).
pub const COORD_BITS: u32 = 12;

/// Exclusive upper bound of a raw coordinate value.
pub const COORD_LIMIT: u16 = 1 << COORD_BITS;
