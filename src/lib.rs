//! # CHSC6X Driver Crate
//!
//! A `no_std` Rust driver for the Chipsemi CHSC6X capacitive single-touch
//! controller, found on 1.28″ round LCD modules such as the **Seeed Studio
//! Round Display for XIAO**.
//!
//! Generic over any blocking I²C bus implementing
//! [`embedded_hal::i2c::I2c`].
//!
//! ## Protocol
//!
//! The CHSC6X exposes a single 5-byte register block at I²C sub-address
//! `0x00`. Each byte means:
//!
//! | Offset | Field        | Notes                              |
//! |-------:|--------------|------------------------------------|
//! | 0      | is_pressed   | 1 = touch active, 0 = released     |
//! | 1      | (padding)    | Ignored                            |
//! | 2      | x            | 0..=239 — 8-bit X coordinate       |
//! | 3      | (padding)    | Ignored                            |
//! | 4      | y            | 0..=239 — 8-bit Y coordinate       |
//!
//! On 240×240 panels the 8-bit coordinates exactly cover the panel; no
//! coordinate scaling is required. (The CHSC6540 sibling part uses a
//! different 7-byte layout with 12-bit coordinates — see the Zephyr
//! `chsc6x` driver for that variant.)
//!
//! Default I²C address: [`DEFAULT_ADDR`] = `0x2E`.
//!
//! ## Usage
//!
//! ```ignore
//! use chsc6x::{Chsc6x, DEFAULT_ADDR};
//!
//! let mut touch = Chsc6x::new(i2c, DEFAULT_ADDR);
//!
//! loop {
//!     match touch.read_touch()? {
//!         Some(p) => log::info!("touch at ({}, {})", p.x, p.y),
//!         None => {} // not pressed
//!     }
//! }
//! ```
//!
//! The driver is stateless — each [`read_touch`](Chsc6x::read_touch)
//! returns the current state. Press / move / release transitions are the
//! caller's responsibility (typical pattern: track `was_pressed` and the
//! `last_point` between polls).

#![no_std]

use embedded_hal::i2c::I2c;

/// Default 7-bit I²C address for the CHSC6X.
///
/// Matches Zephyr's Round Display overlay (`chsc6x@2e`).
pub const DEFAULT_ADDR: u8 = 0x2E;

/// Register sub-address that returns the 5-byte touch report.
const READ_REG: u8 = 0x00;
/// Number of bytes in the touch report.
const READ_LEN: usize = 5;

const PRESS_POS: usize = 0;
const X_POS: usize = 2;
const Y_POS: usize = 4;

/// A single touch point reported by the controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchPoint {
    pub x: u8,
    pub y: u8,
}

/// CHSC6X driver. Generic over the I²C bus type.
pub struct Chsc6x<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C, E> Chsc6x<I2C>
where
    I2C: I2c<Error = E>,
{
    /// Create a new driver. `address` is the 7-bit I²C address — pass
    /// [`DEFAULT_ADDR`] (`0x2E`) for stock Round Display modules.
    pub fn new(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    /// Mutable access to the underlying I²C bus, for sharing or
    /// reconfiguration.
    pub fn bus_mut(&mut self) -> &mut I2C {
        &mut self.i2c
    }

    /// Consume the driver and return the underlying I²C bus.
    pub fn release(self) -> I2C {
        self.i2c
    }

    /// Poll the controller for the current touch state.
    ///
    /// - `Ok(Some(point))` — a touch is active at `point`.
    /// - `Ok(None)` — no touch is currently active.
    /// - `Err(e)` — an I²C transaction failed.
    ///
    /// Polls a fresh 5-byte report each call; safe to call as often as
    /// you want. For low-power applications, gate this on the controller's
    /// INT pin (active-low) instead of polling.
    pub fn read_touch(&mut self) -> Result<Option<TouchPoint>, E> {
        let mut buf = [0u8; READ_LEN];
        self.i2c
            .write_read(self.address, &[READ_REG], &mut buf)?;

        if buf[PRESS_POS] == 0 {
            return Ok(None);
        }

        Ok(Some(TouchPoint {
            x: buf[X_POS],
            y: buf[Y_POS],
        }))
    }
}
