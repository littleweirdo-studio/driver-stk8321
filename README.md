```
 ⢎⡑⢹⠁⣇⠜⢎⡱⢉⡹⠊⡱⢺  ⡏⢱⣏⡱⡇⡇⢸⣏⡉⣏⡱
 ⠢⠜⠸ ⠇⠱⠣⠜⠤⠜⠮⠤⠼⠄ ⠧⠜⠇⠱⠇⠸⠃⠧⠤⠇⠱
 Embedded HAL I2C driver for the STK8321 Digital Output 3-axis MEMS Accelerometer
```

# STK8321 Accelerometer Driver

Embedded HAL I2C driver for the [STK8321 Digital Output 3-axis MEMS Accelerometer](docs/STK8321.pdf).

The STK8321 is a low-power, high-precision 3-axis accelerometer designed for portable applications that require motion sensing with minimal power consumption.

Featuring:
- Ultra-low-power operation with high performance
- 12-bit resolution for precise motion detection
- Digital I/O for easy integration
- Capless design for reduced system complexity

> [!CAUTION]
> This project is actively being developed with frequent breaking changes. APIs may shift, features are incomplete, and stability is not guaranteed. Use at your own risk and expect regular updates that might require code adjustments. Have fun!

> [!IMPORTANT]
> **Hi Squeaky Things** can happen at any time. This driver let the [_Little Weirdo_](https://github.com/hi-squeaky-things/little-weirdo) squeak, squuuueak, squeeeeeaak, squeaaaaaaaaak!

## Examples

In the `examples` folder you'll find:

1. `gyro_test.rs` - Basic example that reads X and Y axis values and prints them when they exceed ±100

## Features

- Read 3-axis accelerometer data (X, Y, Z)
- Check for new data availability
- Device initialization and readiness check
- Chip ID verification
- 12-bit to 16-bit signed integer conversion

## Usage

Add to your `Cargo.toml`:
```toml
[dependencies]
driver_stk8321 = { git = "https://github.com/hi-squeaky-things/driver-stk8321" }
```

## Configuration

The driver is configured for:
- Default I2C address: 0x0F
- 12-bit resolution
- Automatic sign extension

## Credits

- Inspired by various embedded accelerometer drivers
- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)

## License

MIT