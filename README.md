# chsc6x

A `no_std` driver for the Chipsemi CHSC6X capacitive single-touch controllers.

## Features

- Works over any I²C bus, through `embedded-hal` 1.0.
- Reads the position of the touch.
- Rejects reports that the controller did not finish sending.
- No allocation, and no dependency but `embedded-hal`.

The CHSC6540 has a different report and is not supported.

## Usage

```toml
[dependencies]
chsc6x = "0.1"
```

```rust,ignore
use chsc6x::{Chsc6x, DEFAULT_ADDR};

let mut touch = Chsc6x::new(i2c, DEFAULT_ADDR); // 0x2E

loop {
    match touch.read_touch() {
        Ok(Some(point)) => pressed_at(point.x, point.y),
        Ok(None) => released(),
        Err(_) => {} // nothing new, poll again
    }
}
```

The controller now and then does not answer, or stops in the middle of its report. Keep
the last state when `read_touch()` returns an error, and read again.

It can also hold SDA low between reads. An I²C implementation without a timeout may then
block until the controller lets go. Set a timeout, or check that SDA is high before a read.
Clock pulses on SCL make the controller let go sooner.

Its INT line goes low when there is something new to read.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
