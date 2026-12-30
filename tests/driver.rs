//! Tests with a mock I²C bus.

use chsc6x::{Chsc6x, DEFAULT_ADDR, TouchPoint};
use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, Operation};

/// A controller that answers every read with `report`, or not at all.
struct MockBus {
    report: Option<[u8; 8]>,
    /// The address and register of each read.
    reads: Vec<(u8, Vec<u8>)>,
}

impl MockBus {
    fn new(report: [u8; 8]) -> Self {
        Self {
            report: Some(report),
            reads: Vec::new(),
        }
    }
}

impl ErrorType for MockBus {
    type Error = ErrorKind;
}

impl I2c for MockBus {
    fn transaction(&mut self, address: u8, ops: &mut [Operation<'_>]) -> Result<(), ErrorKind> {
        let Some(report) = self.report else {
            return Err(ErrorKind::Other);
        };
        let mut register = Vec::new();
        for op in ops {
            match op {
                Operation::Write(bytes) => register.extend_from_slice(bytes),
                Operation::Read(buf) => buf.copy_from_slice(&report[..buf.len()]),
            }
        }
        self.reads.push((address, register));
        Ok(())
    }
}

#[test]
fn reads_register_0_at_the_given_address() {
    let mut touch = Chsc6x::new(MockBus::new([0; 8]), DEFAULT_ADDR);
    touch.read_touch().unwrap();
    assert_eq!(touch.release().reads, [(0x2E, vec![0x00])]);
}

#[test]
fn a_touch_gives_its_position() {
    for event in [0x00, 0x80] {
        let bus = MockBus::new([0x01, event, 0xAB, 0x00, 0x95, 0x00, 0x00, 0x00]);
        let mut touch = Chsc6x::new(bus, DEFAULT_ADDR);
        assert_eq!(
            touch.read_touch().unwrap(),
            Some(TouchPoint { x: 0xAB, y: 0x95 })
        );
    }
}

#[test]
fn the_whole_coordinate_range_is_valid() {
    let bus = MockBus::new([0x01, 0x80, 0xFF, 0x00, 0xFF, 0x00, 0x00, 0x00]);
    let mut touch = Chsc6x::new(bus, DEFAULT_ADDR);
    assert_eq!(
        touch.read_touch().unwrap(),
        Some(TouchPoint { x: 255, y: 255 })
    );
}

#[test]
fn no_touch_gives_none() {
    let bus = MockBus::new([0x00, 0x40, 0xBA, 0x00, 0x01, 0x00, 0x00, 0x00]);
    let mut touch = Chsc6x::new(bus, DEFAULT_ADDR);
    assert_eq!(touch.read_touch().unwrap(), None);
}

#[test]
fn bus_errors_are_returned() {
    let mut bus = MockBus::new([0; 8]);
    bus.report = None;
    let mut touch = Chsc6x::new(bus, DEFAULT_ADDR);
    assert!(touch.read_touch().is_err());
}

/// The controller can stop driving the bus in the middle of a report. Every bit
/// after that reads as 1.
#[test]
fn a_report_cut_short_is_an_error() {
    let report = [0x01u8, 0x80, 0xAB, 0x00, 0x74, 0x00];
    // Cut at each bit from the first to the last one of the Y coordinate.
    for cut in 0..40 {
        let mut bytes = [0xFF; 8];
        for (i, byte) in report.iter().enumerate() {
            let kept = (cut as usize).saturating_sub(i * 8).min(8);
            bytes[i] = byte | (0xFFu16 >> kept) as u8;
        }
        let mut touch = Chsc6x::new(MockBus::new(bytes), DEFAULT_ADDR);
        assert!(
            touch.read_touch().is_err(),
            "cut after {cut} bits: {bytes:02x?} gave {:?}",
            touch.read_touch()
        );
    }
}
