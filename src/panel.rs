//! Panel slow-control path shared with the touch controller.
//!
//! The CST816D is bonded to the panel glass and its `RST` line is driven by the
//! same TCA6408A I2C port expander that gates the panel `CS` and `RES` pins (see
//! `docs/pcbs/front-panel/README.md`). Bringing the touch controller up therefore
//! means driving that expander, which is why its driver lives beside the touch
//! driver instead of in board code.
//!
//! Like [`Cst816d`](crate::Cst816d), the IO methods exist in a blocking and an
//! `async` flavour selected by the crate's `async` feature.

#[cfg(not(feature = "async"))]
use embedded_hal::i2c::I2c;
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c;

/// 7-bit address of the TCA6408A on the front panel I2C bus.
pub const TCA6408A_ADDR: u8 = 0x21;

/// TCA6408A registers.
pub mod reg {
    /// Input port.
    pub const INPUT: u8 = 0x00;
    /// Output port latch.
    pub const OUTPUT: u8 = 0x01;
    /// Polarity inversion.
    pub const POLARITY: u8 = 0x02;
    /// Configuration (1 = input, 0 = output).
    pub const CONFIG: u8 = 0x03;
}

/// TCA6408A port bit assignments as wired on the front panel.
pub mod bit {
    /// Panel chip-select gate (P5, active low).
    pub const CS: u8 = 5;
    /// Panel reset (P6, active low).
    pub const RES: u8 = 6;
    /// Touch controller reset `TP_RESET` (P7, active low).
    pub const TP_RESET: u8 = 7;
}

/// Every output bit the driver controls: `CS`, `RES`, and `TP_RESET`.
pub const DRIVEN_OUTPUTS: u8 = (1 << bit::CS) | (1 << bit::RES) | (1 << bit::TP_RESET);

/// Boot latch: all three control lines released (high).
///
/// The board pulls `RES` and `TP_RESET` low and `CS` high through 100k resistors,
/// so a released latch leaves the panel reset and the touch controller active
/// only once the firmware explicitly releases those lines.
pub const RELEASED_OUTPUT: u8 = DRIVEN_OUTPUTS;

/// TCA6408A driver over an `embedded-hal` I2C bus.
#[derive(Debug)]
pub struct Tca6408a<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C> Tca6408a<I2C> {
    /// Wrap an I2C bus at [`TCA6408A_ADDR`].
    pub const fn new(i2c: I2C) -> Self {
        Self::with_address(i2c, TCA6408A_ADDR)
    }

    /// Wrap an I2C bus at a custom address.
    pub const fn with_address(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    /// Release the bus.
    pub fn release(self) -> I2C {
        self.i2c
    }

    /// Borrow the bus.
    pub fn bus_mut(&mut self) -> &mut I2C {
        &mut self.i2c
    }
}

#[cfg(not(feature = "async"))]
impl<I2C: I2c> Tca6408a<I2C> {
    /// Configure `CS`, `RES`, and `TP_RESET` as outputs with every line released.
    ///
    /// The latch is written before the direction register so the pins never
    /// glitch, which on this board would pulse the panel and touch controller.
    pub fn init(&mut self) -> Result<(), I2C::Error> {
        self.write_reg(reg::POLARITY, 0)?;
        self.write_reg(reg::OUTPUT, RELEASED_OUTPUT)?;
        self.write_reg(reg::CONFIG, !DRIVEN_OUTPUTS)
    }

    /// Read the raw input port, which carries the five front-panel buttons.
    pub fn read_inputs(&mut self) -> Result<u8, I2C::Error> {
        self.read_reg(reg::INPUT)
    }

    /// Read the output latch.
    pub fn output(&mut self) -> Result<u8, I2C::Error> {
        self.read_reg(reg::OUTPUT)
    }

    /// Drive `TP_RESET` (P7, active low).
    pub fn set_touch_reset(&mut self, asserted: bool) -> Result<(), I2C::Error> {
        self.set_pin(bit::TP_RESET, !asserted)
    }

    /// Drive the panel reset `RES` (P6, active low).
    pub fn set_panel_reset(&mut self, asserted: bool) -> Result<(), I2C::Error> {
        self.set_pin(bit::RES, !asserted)
    }

    /// Drive the panel chip-select gate `CS` (P5, active low).
    pub fn set_panel_cs(&mut self, asserted: bool) -> Result<(), I2C::Error> {
        self.set_pin(bit::CS, !asserted)
    }

    fn set_pin(&mut self, index: u8, level_high: bool) -> Result<(), I2C::Error> {
        let mut latch = self.read_reg(reg::OUTPUT)?;
        if level_high {
            latch |= 1 << index;
        } else {
            latch &= !(1 << index);
        }
        self.write_reg(reg::OUTPUT, latch)
    }

    fn read_reg(&mut self, register: u8) -> Result<u8, I2C::Error> {
        let mut value = [0u8; 1];
        self.i2c
            .write_read(self.address, &[register], &mut value)
            .map(|()| value[0])
    }

    fn write_reg(&mut self, register: u8, value: u8) -> Result<(), I2C::Error> {
        self.i2c.write(self.address, &[register, value])
    }
}

#[cfg(feature = "async")]
impl<I2C: I2c> Tca6408a<I2C> {
    /// Configure `CS`, `RES`, and `TP_RESET` as outputs with every line released.
    ///
    /// The latch is written before the direction register so the pins never
    /// glitch, which on this board would pulse the panel and touch controller.
    pub async fn init(&mut self) -> Result<(), I2C::Error> {
        self.write_reg(reg::POLARITY, 0).await?;
        self.write_reg(reg::OUTPUT, RELEASED_OUTPUT).await?;
        self.write_reg(reg::CONFIG, !DRIVEN_OUTPUTS).await
    }

    /// Read the raw input port, which carries the five front-panel buttons.
    pub async fn read_inputs(&mut self) -> Result<u8, I2C::Error> {
        self.read_reg(reg::INPUT).await
    }

    /// Read the output latch.
    pub async fn output(&mut self) -> Result<u8, I2C::Error> {
        self.read_reg(reg::OUTPUT).await
    }

    /// Drive `TP_RESET` (P7, active low).
    pub async fn set_touch_reset(&mut self, asserted: bool) -> Result<(), I2C::Error> {
        self.set_pin(bit::TP_RESET, !asserted).await
    }

    /// Drive the panel reset `RES` (P6, active low).
    pub async fn set_panel_reset(&mut self, asserted: bool) -> Result<(), I2C::Error> {
        self.set_pin(bit::RES, !asserted).await
    }

    /// Drive the panel chip-select gate `CS` (P5, active low).
    pub async fn set_panel_cs(&mut self, asserted: bool) -> Result<(), I2C::Error> {
        self.set_pin(bit::CS, !asserted).await
    }

    async fn set_pin(&mut self, index: u8, level_high: bool) -> Result<(), I2C::Error> {
        let mut latch = self.read_reg(reg::OUTPUT).await?;
        if level_high {
            latch |= 1 << index;
        } else {
            latch &= !(1 << index);
        }
        self.write_reg(reg::OUTPUT, latch).await
    }

    async fn read_reg(&mut self, register: u8) -> Result<u8, I2C::Error> {
        let mut value = [0u8; 1];
        self.i2c
            .write_read(self.address, &[register], &mut value)
            .await
            .map(|()| value[0])
    }

    async fn write_reg(&mut self, register: u8, value: u8) -> Result<(), I2C::Error> {
        self.i2c.write(self.address, &[register, value]).await
    }
}

#[cfg(test)]
mod tests {
    use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, NoAcknowledgeSource, Operation};

    use super::*;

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

    #[derive(Debug, PartialEq, Eq)]
    struct MockError;

    impl embedded_hal::i2c::Error for MockError {
        fn kind(&self) -> ErrorKind {
            ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address)
        }
    }

    /// Emulates the TCA6408A register file and records the bus traffic.
    #[derive(Default)]
    struct MockBus {
        address: u8,
        latch: u8,
        config: u8,
        polarity: u8,
        input: u8,
        writes: std::vec::Vec<(u8, u8)>,
    }

    impl ErrorType for MockBus {
        type Error = MockError;
    }

    impl I2c for MockBus {
        fn transaction(
            &mut self,
            address: u8,
            operations: &mut [Operation<'_>],
        ) -> Result<(), Self::Error> {
            self.address = address;
            let mut register = None;
            for operation in operations.iter_mut() {
                match operation {
                    Operation::Write(bytes) => match bytes {
                        [reg_addr, value] => {
                            self.writes.push((*reg_addr, *value));
                            register = Some(*reg_addr);
                            match *reg_addr {
                                reg::OUTPUT => self.latch = *value,
                                reg::CONFIG => self.config = *value,
                                reg::POLARITY => self.polarity = *value,
                                reg::INPUT => {}
                                _ => return Err(MockError),
                            }
                        }
                        [reg_addr] => register = Some(*reg_addr),
                        _ => return Err(MockError),
                    },
                    Operation::Read(buf) => {
                        let reg_addr = register.ok_or(MockError)?;
                        if buf.len() != 1 {
                            return Err(MockError);
                        }
                        buf[0] = self.register_value(reg_addr);
                    }
                }
            }
            Ok(())
        }
    }

    #[cfg(feature = "async")]
    impl embedded_hal_async::i2c::I2c for MockBus {
        async fn read(&mut self, address: u8, read: &mut [u8]) -> Result<(), Self::Error> {
            let mut ops = [Operation::Read(read)];
            I2c::transaction(self, address, &mut ops)
        }

        async fn write(&mut self, address: u8, write: &[u8]) -> Result<(), Self::Error> {
            let mut ops = [Operation::Write(write)];
            I2c::transaction(self, address, &mut ops)
        }

        async fn write_read(
            &mut self,
            address: u8,
            write: &[u8],
            read: &mut [u8],
        ) -> Result<(), Self::Error> {
            let mut ops = [Operation::Write(write), Operation::Read(read)];
            I2c::transaction(self, address, &mut ops)
        }

        async fn transaction(
            &mut self,
            address: u8,
            operations: &mut [embedded_hal_async::i2c::Operation<'_>],
        ) -> Result<(), Self::Error> {
            self.address = address;
            let mut register = None;
            for operation in operations {
                match operation {
                    embedded_hal_async::i2c::Operation::Write(bytes) => {
                        let mut ops = [Operation::Write(bytes)];
                        I2c::transaction(self, address, &mut ops)?;
                        if let [reg_addr] = bytes {
                            register = Some(*reg_addr);
                        }
                    }
                    embedded_hal_async::i2c::Operation::Read(buf) => {
                        let reg_addr = register.ok_or(MockError)?;
                        buf[0] = self.register_value(reg_addr);
                    }
                }
            }
            Ok(())
        }
    }

    impl MockBus {
        fn register_value(&self, reg_addr: u8) -> u8 {
            match reg_addr {
                reg::INPUT => self.input,
                reg::OUTPUT => self.latch,
                reg::CONFIG => self.config,
                reg::POLARITY => self.polarity,
                _ => 0,
            }
        }
    }

    #[test]
    fn init_sets_latch_before_direction() {
        let mut bus = MockBus::default();
        let mut expander = Tca6408a::new(&mut bus);
        run!(expander.init()).unwrap_or(());
        assert_eq!(bus.address, TCA6408A_ADDR);
        assert_eq!(
            bus.writes,
            std::vec![
                (reg::POLARITY, 0),
                (reg::OUTPUT, RELEASED_OUTPUT),
                (reg::CONFIG, !DRIVEN_OUTPUTS),
            ]
        );
        assert_eq!(bus.config & DRIVEN_OUTPUTS, 0);
        assert_eq!(bus.latch, RELEASED_OUTPUT);
    }

    #[test]
    fn touch_reset_drives_only_p7() {
        let mut bus = MockBus::default();
        {
            let mut expander = Tca6408a::new(&mut bus);
            run!(expander.init()).unwrap_or(());
            run!(expander.set_touch_reset(true)).unwrap_or(());
        }
        assert_eq!(bus.latch, RELEASED_OUTPUT & !(1 << bit::TP_RESET));
        {
            let mut expander = Tca6408a::new(&mut bus);
            run!(expander.set_touch_reset(false)).unwrap_or(());
        }
        assert_eq!(bus.latch, RELEASED_OUTPUT);
    }

    #[test]
    fn panel_reset_and_cs_are_independent_bits() {
        let mut bus = MockBus::default();
        {
            let mut expander = Tca6408a::new(&mut bus);
            run!(expander.init()).unwrap_or(());
            run!(expander.set_panel_reset(true)).unwrap_or(());
            run!(expander.set_panel_cs(true)).unwrap_or(());
        }
        assert_eq!(
            bus.latch,
            RELEASED_OUTPUT & !(1 << bit::RES) & !(1 << bit::CS)
        );
        assert_eq!(bus.latch & (1 << bit::TP_RESET), 1 << bit::TP_RESET);
    }

    #[test]
    fn read_inputs_returns_raw_port() {
        let mut bus = MockBus {
            input: 0b1001_0110,
            ..MockBus::default()
        };
        let mut expander = Tca6408a::new(&mut bus);
        assert_eq!(run!(expander.read_inputs()).ok(), Some(0b1001_0110));
    }
}
