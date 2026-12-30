#![no_std]
#![doc = include_str!("../README.md")]

use embedded_hal_async::i2c::I2c;
use registers::*;

/// Default 7-bit I2C address for the STK8321 (SA0 low).
pub const STK8321_I2C_ADDR: u8 = 0x0F;

/// Alternate 7-bit I2C address for the STK8321 (SA0 high).
pub const STK8321_I2C_ADDR_ALT: u8 = 0x1F;

/// Chip ID returned by the STK8321 in [`registers::CHIP_ID`].
pub const STK8321_CHIP_ID: u8 = 0x23;

/// Output data bandwidth selection values for [`registers::BANDWIDTHSEL`].
pub mod bandwidth {
    /// 7.81 Hz output data bandwidth.
    pub const BW_7_81_HZ: u8 = 0x08;
    /// 15.63 Hz output data bandwidth.
    pub const BW_15_63_HZ: u8 = 0x09;
    /// 31.25 Hz output data bandwidth.
    pub const BW_31_25_HZ: u8 = 0x0A;
    /// 62.5 Hz output data bandwidth.
    pub const BW_62_5_HZ: u8 = 0x0B;
    /// 125 Hz output data bandwidth.
    pub const BW_125_HZ: u8 = 0x0C;
    /// 250 Hz output data bandwidth.
    pub const BW_250_HZ: u8 = 0x0D;
    /// 500 Hz output data bandwidth.
    pub const BW_500_HZ: u8 = 0x0E;
    /// 1000 Hz output data bandwidth.
    pub const BW_1000_HZ: u8 = 0x0F;
}

/// Register addresses for the STK8321.
pub mod registers {
    /// Chip ID and revision register.
    pub const CHIP_ID: u8 = 0x00;
    /// X-axis output register: bits 7:4 hold `XOUT3:0`, bit 0 holds `NEW_X`.
    pub const XOUT1: u8 = 0x02;
    /// X-axis output register: bits 7:0 hold `XOUT11:4`.
    pub const XOUT2: u8 = 0x03;
    /// Y-axis output register: bits 7:4 hold `YOUT3:0`, bit 0 holds `NEW_Y`.
    pub const YOUT1: u8 = 0x04;
    /// Y-axis output register: bits 7:0 hold `YOUT11:4`.
    pub const YOUT2: u8 = 0x05;
    /// Z-axis output register: bits 7:4 hold `ZOUT3:0`, bit 0 holds `NEW_Z`.
    pub const ZOUT1: u8 = 0x06;
    /// Z-axis output register: bits 7:0 hold `ZOUT11:4`.
    pub const ZOUT2: u8 = 0x07;
    /// Output data bandwidth selection register.
    ///
    /// Set the sensor to suspend mode before changing this register to ensure
    /// correct output data.
    pub const BANDWIDTHSEL: u8 = 0x10;
}

/// Async I2C driver for the STK8321 accelerometer.
#[derive(Debug, Copy, Clone)]
pub struct STK8321<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C: I2c> STK8321<I2C> {
    /// Creates a driver using the default I2C address [`STK8321_I2C_ADDR`].
    #[must_use]
    pub fn new(i2c: I2C) -> Self {
        Self {
            i2c,
            address: STK8321_I2C_ADDR,
        }
    }

    /// Creates a driver using a custom I2C address.
    ///
    /// Use [`STK8321_I2C_ADDR_ALT`] for devices with SA0 tied high.
    #[must_use]
    pub fn with_address(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    /// Initializes the sensor with a 62.5 Hz output bandwidth.
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if the
    /// configuration write fails.
    pub async fn init(&mut self) -> Result<(), I2C::Error> {
        self.set_bandwidth(bandwidth::BW_62_5_HZ).await
    }

    /// Sets the output data bandwidth from the [`bandwidth`] constants.
    ///
    /// The datasheet recommends setting suspend mode before changing
    /// [`registers::BANDWIDTHSEL`].
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if the write fails.
    pub async fn set_bandwidth(&mut self, bandwidth: u8) -> Result<(), I2C::Error> {
        self.write_register(registers::BANDWIDTHSEL, bandwidth)
            .await
    }

    /// Returns `true` when the chip ID matches [`STK8321_CHIP_ID`].
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if the read fails.
    #[doc(alias = "ready")]
    pub async fn is_ready(&mut self) -> Result<bool, I2C::Error> {
        Ok(self.chip_id().await? == STK8321_CHIP_ID)
    }

    /// Reads the chip ID and revision register.
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if the read fails.
    #[doc(alias = "get_chip_id")]
    pub async fn chip_id(&mut self) -> Result<u8, I2C::Error> {
        self.read_register(registers::CHIP_ID).await
    }

    /// Returns `true` when the X axis has new data.
    ///
    /// Checks the `NEW_X` flag in [`registers::XOUT1`].
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if the read fails.
    pub async fn has_new_x(&mut self) -> Result<bool, I2C::Error> {
        self.has_new_data(registers::XOUT1).await
    }

    /// Returns `true` when the Y axis has new data.
    ///
    /// Checks the `NEW_Y` flag in [`registers::YOUT1`].
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if the read fails.
    pub async fn has_new_y(&mut self) -> Result<bool, I2C::Error> {
        self.has_new_data(registers::YOUT1).await
    }

    /// Returns `true` when the Z axis has new data.
    ///
    /// Checks the `NEW_Z` flag in [`registers::ZOUT1`].
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if the read fails.
    pub async fn has_new_z(&mut self) -> Result<bool, I2C::Error> {
        self.has_new_data(registers::ZOUT1).await
    }

    /// Reads the X-axis acceleration as a signed `i16`.
    ///
    /// The raw 12-bit two's-complement sample is sign-extended to `i16`.
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if either read fails.
    pub async fn read_x(&mut self) -> Result<i16, I2C::Error> {
        self.read_axis(registers::XOUT1, registers::XOUT2).await
    }

    /// Reads the Y-axis acceleration as a signed `i16`.
    ///
    /// The raw 12-bit two's-complement sample is sign-extended to `i16`.
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if either read fails.
    pub async fn read_y(&mut self) -> Result<i16, I2C::Error> {
        self.read_axis(registers::YOUT1, registers::YOUT2).await
    }

    /// Reads the Z-axis acceleration as a signed `i16`.
    ///
    /// The raw 12-bit two's-complement sample is sign-extended to `i16`.
    ///
    /// # Errors
    ///
    /// Returns the I2C bus error from the [`I2c`] implementation if either read fails.
    pub async fn read_z(&mut self) -> Result<i16, I2C::Error> {
        self.read_axis(registers::ZOUT1, registers::ZOUT2).await
    }

    async fn has_new_data(&mut self, register: u8) -> Result<bool, I2C::Error> {
        let value = self.read_register(register).await?;
        Ok(has_new_data_flag(value))
    }

    async fn read_axis(&mut self, low_register: u8, high_register: u8) -> Result<i16, I2C::Error> {
        let low = self.read_register(low_register).await?;
        let high = self.read_register(high_register).await?;
        Ok(decode_axis(low, high))
    }

    async fn read_register(&mut self, register: u8) -> Result<u8, I2C::Error> {
        let mut buffer = [0u8; 1];
        self.i2c
            .write_read(self.address, &[register], &mut buffer)
            .await?;
        let [value] = buffer;
        Ok(value)
    }

    async fn write_register(&mut self, register: u8, value: u8) -> Result<(), I2C::Error> {
        self.i2c.write(self.address, &[register, value]).await
    }
}

fn has_new_data_flag(register_value: u8) -> bool {
    register_value & 0x01 != 0
}

fn decode_axis(low: u8, high: u8) -> i16 {
    let raw = (u16::from(high) << 4) | u16::from(low >> 4);
    if raw & 0x0800 != 0 {
        (raw | 0xF000) as i16
    } else {
        raw as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_positive_twelve_bit_sample() {
        assert_eq!(decode_axis(0x30, 0x12), 0x123);
    }

    #[test]
    fn decodes_negative_twelve_bit_sample() {
        assert_eq!(decode_axis(0xF0, 0xFF), -1);
        assert_eq!(decode_axis(0x00, 0x80), -2048);
    }

    #[test]
    fn ignores_low_nibble_and_reserved_bits() {
        assert_eq!(decode_axis(0xAF, 0x01), 0x1A);
    }

    #[test]
    fn new_data_flag_uses_bit_zero() {
        assert!(has_new_data_flag(0x01));
        assert!(has_new_data_flag(0x81));
        assert!(!has_new_data_flag(0x00));
        assert!(!has_new_data_flag(0x80));
    }
}
