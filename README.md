# chsc6x

A `no_std` Rust driver for the **Chipsemi CHSC6X** capacitive single-touch
controller.

The CHSC6X is found on 1.28″ round LCD modules including the **Seeed Studio
Round Display for XIAO** and similar designs that pair a GC9A01 panel with
a tiny capacitive touch overlay.

## Protocol

The driver speaks the simple 5-byte register protocol used by Zephyr's
`chipsemi,chsc6x` input driver: a single I²C burst read at sub-address
`0x00` returns `[is_pressed, _, x, _, y]` with 8-bit coordinates that
exactly cover a 240×240 panel.

The CHSC6540 sibling (12-bit, 7-byte report) is **not** supported — its
layout differs.

## Usage

```rust,ignore
use chsc6x::{Chsc6x, DEFAULT_ADDR};

let mut touch = Chsc6x::new(i2c, DEFAULT_ADDR); // 0x2E

if let Some(point) = touch.read_touch()? {
    log::info!("touch at ({}, {})", point.x, point.y);
}
```

The driver is stateless — `read_touch()` returns the current state. Press /
move / release transitions are the caller's responsibility (track
`was_pressed` and the previous point between polls).

For low-power use, the CHSC6X has an active-low INT pin that asserts when
new touch data is available — gate `read_touch()` on a falling-edge
interrupt instead of polling.

## License

MIT OR Apache-2.0.
