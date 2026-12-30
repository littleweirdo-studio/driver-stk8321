```text
 ⢎⡑⢹⠁⣇⠜⢎⡱⢉⡹⠊⡱⢺  ⡏⢱⣏⡱⡇⡇⢸⣏⡉⣏⡱
 ⠢⠜⠸ ⠇⠱⠣⠜⠤⠜⠮⠤⠼⠄ ⠧⠜⠇⠱⠇⠸⠃⠧⠤⠇⠱
 Embedded HAL I2C driver for the STK8321 Digital Output 3-axis MEMS Accelerometer
```

# STK8321 Accelerometer Driver

Async `no_std` I2C driver for the [STK8321 Digital Output 3-axis MEMS Accelerometer](docs/STK8321.pdf). It uses `embedded-hal-async` 1.0.

> [!CAUTION]
> This crate is pre-1.0. Minor releases can contain breaking API changes.

> [!IMPORTANT]
> **Hi Squeaky Things** can happen at any time. This driver lets the [_Little Weirdo_](https://github.com/hi-squeaky-things/little-weirdo) squeak, squuuueak, squeeeeeaak, squeaaaaaaaaak!

## Features

- Async I2C interface through `embedded-hal-async`
- 12-bit X, Y, and Z acceleration readings, sign-extended to `i16`
- Per-axis new-data flags
- Chip ID verification and selectable output bandwidth
- Default `0x0F` I2C address plus support for the alternate `0x1F` address

## Usage

Add the crate to `Cargo.toml`:

```toml
[dependencies]
driver_stk8321 = "0.2.0"
```

Read one axis from an async I2C bus:

```rust
use driver_stk8321::STK8321;
use embedded_hal_async::i2c::I2c;

async fn read_x<I2C: I2c>(i2c: I2C) -> Result<i16, I2C::Error> {
    let mut sensor = STK8321::new(i2c);
    sensor.init().await?;
    sensor.read_x().await
}
```

| Method | Purpose |
| --- | --- |
| `new` / `with_address` | Create a driver at the default or a custom I2C address |
| `init` | Set the output bandwidth to 62.5 Hz |
| `set_bandwidth` | Select a bandwidth from the `bandwidth` constants |
| `is_ready` | Check that the chip ID matches `STK8321_CHIP_ID` |
| `chip_id` | Read the chip ID register |
| `has_new_x` / `has_new_y` / `has_new_z` | Check the new-data flag for an axis |
| `read_x` / `read_y` / `read_z` | Read a signed 12-bit axis value |

## Examples

`examples/gyro_test.rs` targets an ESP32-S3 with `esp-hal` and `esp-rtos`. It reads the X and Y axes and prints values above ±100. The driver itself has no chip-family dependency.

## Configuration

- Default I2C address: `0x0F`. Use `STK8321_I2C_ADDR_ALT` (`0x1F`) with `with_address` when SA0 is high.
- Resolution: 12 bits, two's complement, returned as `i16`.
- Default output bandwidth: 62.5 Hz, set by `init`.
- Bandwidth constants: `bandwidth::BW_7_81_HZ` through `bandwidth::BW_1000_HZ`.

See [CHANGELOG.md](CHANGELOG.md) for release notes.

## Credits

- Header font: [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)

## License

MIT
