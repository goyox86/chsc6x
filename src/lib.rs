//! # CHSC6X Driver Crate
//!
//! A driver for the Chipsemi CHSC6X capacitive single-touch controllers, over any
//! I²C bus that implements [`embedded_hal::i2c::I2c`].
//!
//! ```ignore
//! use chsc6x::{Chsc6x, DEFAULT_ADDR};
//!
//! let mut touch = Chsc6x::new(i2c, DEFAULT_ADDR);
//!
//! loop {
//!     match touch.read_touch() {
//!         Ok(Some(point)) => pressed_at(point.x, point.y),
//!         Ok(None) => released(),
//!         Err(_) => {} // nothing new, poll again
//!     }
//! }
//! ```
//!
//! ## Held bus
//!
//! The controller can hold SDA low between reads. An I²C implementation without a
//! timeout may then block until the controller lets go. Set a timeout, or check
//! that SDA is high before a read. Clock pulses on SCL make the controller let go
//! sooner.
//!
//! ## Report
//!
//! | Byte | Meaning                                                              |
//! |-----:|----------------------------------------------------------------------|
//! | 0    | Number of touches, 0 or 1                                            |
//! | 1    | Event, in the top two bits: 0 pressed, 1 released, 2 held            |
//! | 2    | X                                                                    |
//! | 3    | 0                                                                    |
//! | 4    | Y                                                                    |
//! | 5    | 0. The driver reads it to tell whether the report is complete        |
//!
//! The CHSC6540 has a different report and is not supported.

#![no_std]
#![warn(missing_docs)]

use embedded_hal::i2c::I2c;

/// The controller's usual 7-bit I²C address.
pub const DEFAULT_ADDR: u8 = 0x2E;

/// Register of the touch report.
const REPORT: u8 = 0x00;
const REPORT_LEN: usize = 6;

/// Position of a touch, in the controller's coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchPoint {
    /// Horizontal position.
    pub x: u8,
    /// Vertical position.
    pub y: u8,
}

/// Why a read gave no touch state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    /// The I²C transfer failed.
    I2c(E),
    /// The controller stopped sending before the end of its report.
    Incomplete,
}

/// CHSC6X driver, generic over the I²C bus.
#[derive(Debug)]
pub struct Chsc6x<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C: I2c> Chsc6x<I2C> {
    /// Create a driver for the controller at the 7-bit `address`, usually
    /// [`DEFAULT_ADDR`].
    pub fn new(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    /// The I²C bus.
    pub fn bus_mut(&mut self) -> &mut I2C {
        &mut self.i2c
    }

    /// Drop the driver and return the I²C bus.
    pub fn release(self) -> I2C {
        self.i2c
    }

    /// Read the current touch, or `None` if there is none.
    ///
    /// The controller now and then does not answer, or stops in the middle of its
    /// report, with or without a touch. Keep the last state when this returns an
    /// error, and read again.
    pub fn read_touch(&mut self) -> Result<Option<TouchPoint>, Error<I2C::Error>> {
        let mut report = [0; REPORT_LEN];
        self.i2c
            .write_read(self.address, &[REPORT], &mut report)
            .map_err(Error::I2c)?;

        let [touches, _event, x, _, y, end] = report;
        // Once the controller stops, the bus reads as ones.
        if end == 0xFF {
            return Err(Error::Incomplete);
        }
        Ok((touches != 0).then_some(TouchPoint { x, y }))
    }
}
