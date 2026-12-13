//! Register access over an `embedded-hal` I2C bus.
//!
//! The driver owns no pins: reset (`RST`) and interrupt (`IRQ`) lines stay with
//! the board code, which is the only place that knows how they are routed (on
//! the Mains Aegis front panel, `TP_RESET` is driven by a TCA6408A port bit).
//!
//! Two I2C flavours share one construction API:
//!
//! - default build: [`embedded_hal::i2c::I2c`] (blocking)
//! - `async` feature: [`embedded_hal_async::i2c::I2c`], with every IO method
//!   becoming `async fn`
//!
//! Both expose the same names, so a caller migrating between them only adds
//! `.await`.

use crate::logic::TouchSnapshot;
use crate::regs;

#[cfg(not(feature = "async"))]
use embedded_hal::i2c::{I2c, Operation};
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c;

/// Driver configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    /// 7-bit I2C address; defaults to [`regs::ADDR`](crate::regs::ADDR).
    pub address: u8,
}

impl Config {
    /// Configuration for the default address `0x15`.
    pub const fn new() -> Self {
        Self {
            address: regs::ADDR,
        }
    }

    /// Override the address for boards that strap a different value.
    pub const fn with_address(self, address: u8) -> Self {
        Self { address }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

impl From<u8> for Config {
    fn from(address: u8) -> Self {
        Self { address }
    }
}

/// CST816D touch controller driver.
#[derive(Debug)]
pub struct Cst816d<BUS> {
    bus: BUS,
    config: Config,
}

impl<BUS> Cst816d<BUS> {
    /// Wrap an I2C bus.
    pub const fn new(bus: BUS, config: Config) -> Self {
        Self { bus, config }
    }

    /// The configured address.
    pub const fn address(&self) -> u8 {
        self.config.address
    }

    /// Release the bus.
    pub fn release(self) -> BUS {
        self.bus
    }

    /// Borrow the bus (for example to share it with the panel slow-control
    /// expander on the same I2C port).
    pub fn bus_mut(&mut self) -> &mut BUS {
        &mut self.bus
    }
}

#[cfg(not(feature = "async"))]
impl<BUS: I2c> Cst816d<BUS> {
    /// Probe the controller by reading the finger-number register.
    ///
    /// A NACK means the controller is absent, still held in reset, or the bus is
    /// wedged.
    pub fn probe(&mut self) -> Result<(), BUS::Error> {
        self.read_register(regs::REG_FINGER_NUM).map(|_| ())
    }

    /// Read the contiguous touch header (`0x01..=0x06`).
    ///
    /// The controller raises IRQ for both touch and release reports. A release
    /// report has `finger_count == 0`; use [`TouchSnapshot::has_contact`] to tell
    /// them apart instead of comparing coordinates.
    pub fn read_touch(&mut self) -> Result<TouchSnapshot, BUS::Error> {
        let mut header = [0u8; regs::TOUCH_HEADER_LEN];
        self.bus
            .write_read(
                self.config.address,
                &[regs::TOUCH_HEADER_START],
                &mut header,
            )
            .map(|()| TouchSnapshot::from_header_bytes(header))
    }

    /// Read one register.
    pub fn read_register(&mut self, register: u8) -> Result<u8, BUS::Error> {
        let mut value = [0u8; 1];
        self.bus
            .write_read(self.config.address, &[register], &mut value)
            .map(|()| value[0])
    }

    /// Read `buf.len()` bytes starting at `register`.
    pub fn read_registers(&mut self, register: u8, buf: &mut [u8]) -> Result<(), BUS::Error> {
        self.bus.write_read(self.config.address, &[register], buf)
    }

    /// Write one register.
    pub fn write_register(&mut self, register: u8, value: u8) -> Result<(), BUS::Error> {
        self.bus.write(self.config.address, &[register, value])
    }

    /// Read several registers in one chained transfer.
    pub fn read_chained(&mut self, register: u8, buf: &mut [u8]) -> Result<(), BUS::Error> {
        self.bus.transaction(
            self.config.address,
            &mut [Operation::Write(&[register]), Operation::Read(buf)],
        )
    }
}

#[cfg(feature = "async")]
impl<BUS: I2c> Cst816d<BUS> {
    /// Probe the controller by reading the finger-number register.
    ///
    /// A NACK means the controller is absent, still held in reset, or the bus is
    /// wedged.
    pub async fn probe(&mut self) -> Result<(), BUS::Error> {
        self.read_register(regs::REG_FINGER_NUM).await.map(|_| ())
    }

    /// Read the contiguous touch header (`0x01..=0x06`).
    ///
    /// The controller raises IRQ for both touch and release reports. A release
    /// report has `finger_count == 0`; use [`TouchSnapshot::has_contact`] to tell
    /// them apart instead of comparing coordinates.
    pub async fn read_touch(&mut self) -> Result<TouchSnapshot, BUS::Error> {
        let mut header = [0u8; regs::TOUCH_HEADER_LEN];
        self.bus
            .write_read(
                self.config.address,
                &[regs::TOUCH_HEADER_START],
                &mut header,
            )
            .await
            .map(|()| TouchSnapshot::from_header_bytes(header))
    }

    /// Read one register.
    pub async fn read_register(&mut self, register: u8) -> Result<u8, BUS::Error> {
        let mut value = [0u8; 1];
        self.bus
            .write_read(self.config.address, &[register], &mut value)
            .await
            .map(|()| value[0])
    }

    /// Read `buf.len()` bytes starting at `register`.
    pub async fn read_registers(&mut self, register: u8, buf: &mut [u8]) -> Result<(), BUS::Error> {
        self.bus
            .write_read(self.config.address, &[register], buf)
            .await
    }

    /// Write one register.
    pub async fn write_register(&mut self, register: u8, value: u8) -> Result<(), BUS::Error> {
        self.bus
            .write(self.config.address, &[register, value])
            .await
    }

    /// Read several registers in one chained transfer.
    pub async fn read_chained(&mut self, register: u8, buf: &mut [u8]) -> Result<(), BUS::Error> {
        use embedded_hal_async::i2c::Operation;
        self.bus
            .transaction(
                self.config.address,
                &mut [Operation::Write(&[register]), Operation::Read(buf)],
            )
            .await
    }
}

#[cfg(test)]
pub(crate) mod tests_support {
    use std::collections::VecDeque;
    use std::vec::Vec;

    use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, NoAcknowledgeSource, Operation};

    /// Recording I2C bus: serves queued reads and records writes.
    ///
    /// Implements both the blocking and the async I2C traits so the same test
    /// bodies cover either build (the async trait's methods are declared `async`,
    /// which is what the driver awaits).
    #[derive(Default)]
    pub struct MockI2c {
        pub address: u8,
        pub reads: VecDeque<Vec<u8>>,
        pub writes: Vec<Vec<u8>>,
        pub transactions: Vec<Vec<u8>>,
        pub fail_reads: bool,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct MockError;

    impl embedded_hal::i2c::Error for MockError {
        fn kind(&self) -> ErrorKind {
            ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address)
        }
    }

    impl ErrorType for MockI2c {
        type Error = MockError;
    }

    impl MockI2c {
        pub fn queue_read(&mut self, bytes: &[u8]) {
            self.reads.push_back(bytes.to_vec());
        }

        fn serve(
            &mut self,
            address: u8,
            operations: &mut [Operation<'_>],
        ) -> Result<(), MockError> {
            self.address = address;
            let mut register = None;
            for operation in operations {
                match operation {
                    Operation::Write(bytes) => {
                        self.writes.push(bytes.to_vec());
                        if let [reg] = bytes {
                            register = Some(*reg);
                        }
                    }
                    Operation::Read(buf) => {
                        if self.fail_reads {
                            return Err(MockError);
                        }
                        let queued = self.reads.pop_front().ok_or(MockError)?;
                        if queued.len() != buf.len() {
                            return Err(MockError);
                        }
                        buf.copy_from_slice(&queued);
                        let mut record = Vec::new();
                        if let Some(reg) = register {
                            record.push(reg);
                        }
                        record.extend_from_slice(&queued);
                        self.transactions.push(record);
                    }
                }
            }
            Ok(())
        }
    }

    impl I2c for MockI2c {
        fn transaction(
            &mut self,
            address: u8,
            operations: &mut [Operation<'_>],
        ) -> Result<(), Self::Error> {
            self.serve(address, operations)
        }
    }

    #[cfg(feature = "async")]
    impl embedded_hal_async::i2c::I2c for MockI2c {
        async fn read(&mut self, address: u8, read: &mut [u8]) -> Result<(), Self::Error> {
            let mut ops = [Operation::Read(read)];
            self.serve(address, &mut ops)
        }

        async fn write(&mut self, address: u8, write: &[u8]) -> Result<(), Self::Error> {
            let mut ops = [Operation::Write(write)];
            self.serve(address, &mut ops)
        }

        async fn write_read(
            &mut self,
            address: u8,
            write: &[u8],
            read: &mut [u8],
        ) -> Result<(), Self::Error> {
            let mut ops = [Operation::Write(write), Operation::Read(read)];
            self.serve(address, &mut ops)
        }

        async fn transaction(
            &mut self,
            address: u8,
            operations: &mut [embedded_hal_async::i2c::Operation<'_>],
        ) -> Result<(), Self::Error> {
            // The async operation type is a separate enum from the blocking one;
            // walk it and feed the shared recorder with blocking equivalents.
            self.address = address;
            let mut register = None;
            for operation in operations {
                match operation {
                    embedded_hal_async::i2c::Operation::Write(bytes) => {
                        let mut ops = [Operation::Write(bytes)];
                        self.serve_with_register(address, &mut ops, &mut register)?;
                    }
                    embedded_hal_async::i2c::Operation::Read(buf) => {
                        let reg = register.ok_or(MockError)?;
                        let queued = self.reads.pop_front().ok_or(MockError)?;
                        if queued.len() != buf.len() {
                            return Err(MockError);
                        }
                        buf.copy_from_slice(&queued);
                        self.transactions.push(std::vec![reg]);
                    }
                }
            }
            Ok(())
        }
    }

    #[cfg(feature = "async")]
    impl MockI2c {
        fn serve_with_register(
            &mut self,
            address: u8,
            operations: &mut [Operation<'_>],
            register: &mut Option<u8>,
        ) -> Result<(), MockError> {
            self.address = address;
            for operation in operations {
                if let Operation::Write(bytes) = operation {
                    self.writes.push(bytes.to_vec());
                    if let [reg] = bytes {
                        *register = Some(*reg);
                    }
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::tests_support::MockI2c;
    use super::*;
    use crate::logic::TouchSnapshot;

    // Sync build awaits nothing; async build needs a tiny executor. Both paths
    // run the same assertions against the same mock.
    #[cfg(not(feature = "async"))]
    macro_rules! run {
        ($body:expr) => {
            $body
        };
    }
    #[cfg(feature = "async")]
    macro_rules! run {
        ($body:expr) => {
            pollster::block_on($body)
        };
    }

    #[test]
    fn read_touch_targets_header_and_parses_coordinates() {
        let mut bus = MockI2c::default();
        bus.queue_read(&[0x02, 0x01, 0x00, 0x40, 0x01, 0x2C]);
        let mut driver = Cst816d::new(bus, Config::default());

        let snapshot = run!(driver.read_touch()).unwrap_or_default();
        assert_eq!(driver.address(), regs::ADDR);
        assert_eq!(
            snapshot,
            TouchSnapshot {
                gesture_raw: 0x02,
                finger_count: 1,
                raw_x: 0x40,
                raw_y: 0x12C,
            }
        );

        let bus = driver.release();
        assert_eq!(bus.address, regs::ADDR);
        assert_eq!(bus.writes, std::vec![std::vec![regs::TOUCH_HEADER_START]]);
    }

    #[test]
    fn probe_reads_finger_register() {
        let mut bus = MockI2c::default();
        bus.queue_read(&[0]);
        let mut driver = Cst816d::new(bus, Config::from(0x15));
        assert!(run!(driver.probe()).is_ok());
        assert_eq!(
            driver.release().writes,
            std::vec![std::vec![regs::REG_FINGER_NUM]]
        );
    }

    #[test]
    fn bus_errors_surface_to_the_caller() {
        let bus = MockI2c {
            fail_reads: true,
            ..MockI2c::default()
        };
        let mut driver = Cst816d::new(bus, Config::default());
        assert!(run!(driver.read_touch()).is_err());
    }

    #[test]
    fn writes_are_single_register_pairs() {
        let mut bus = MockI2c::default();
        let mut driver = Cst816d::new(&mut bus, Config::default());
        run!(driver.write_register(0xFA, 0x55)).unwrap();
        let bus = driver.release();
        assert_eq!(bus.address, regs::ADDR);
        assert_eq!(bus.writes, std::vec![std::vec![0xFA, 0x55]]);
    }

    #[test]
    fn chained_read_uses_one_transfer() {
        let mut bus = MockI2c::default();
        bus.queue_read(&[0xAA, 0xBB]);
        let mut driver = Cst816d::new(&mut bus, Config::default());
        let mut buf = [0u8; 2];
        run!(driver.read_chained(0x21, &mut buf)).unwrap();
        assert_eq!(buf, [0xAA, 0xBB]);
        assert_eq!(bus.address, regs::ADDR);
    }
}
