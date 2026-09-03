#![no_std]
//!
//! Embedded Hal I2C Driver for the STK8321 gyro chip
//!
//! Example usage:
//! ```

use embedded_hal_async::i2c::I2c;
use registers::*;

#[derive(Debug, Copy, Clone)]
pub struct STK8321<I2C> {
    i2c: I2C,
    address: u8,
}

pub const STK8321_I2C_ADDR: u8 = 0x0F;
pub const STK8321_CHIP_ID: u8 = 0x23;

pub mod bandwith {
    //
    pub const BW_7_81_HZ: u8 = 0x08;
    pub const BW_15_63_HZ: u8 = 0x09;
    pub const BW_31_25_HZ: u8 = 0x0A;
    pub const BW_62_5_HZ: u8 = 0x0B;
    pub const BW_125_HZ: u8 = 0x0C;
    pub const BW_250_HZ: u8 = 0x0D;
    pub const BW_500_HZ: u8 = 0x0E;
    pub const BW_1000_HZ: u8 = 0x0F;
}

pub mod registers {
    //
    pub const CHIP_ID: u8 = 0x00;
    pub const XOUT1: u8 = 0x02;
    pub const XOUT2: u8 = 0x03;
    pub const YOUT1: u8 = 0x04;
    pub const YOUT2: u8 = 0x05;
    pub const ZOUT1: u8 = 0x06;
    pub const ZOUT2: u8 = 0x07;
    /// This register contains the output data bandwidth selection. It is recommended that set the suspend mode before changing the register BWSEL(0x10) to ensure correct output data.
    pub const BANDWIDTHSEL: u8 = 0x10;
}

impl<I2C: I2c> STK8321<I2C> {
    /// Create new builder with a default I2C address of 0x0F
    #[allow(clippy::new_ret_no_self)]
    pub fn new(i2c: I2C) -> Self {
        STK8321 {
            i2c,
            address: STK8321_I2C_ADDR,
        }
    }

    pub async fn init(&mut self) -> Result<bool, I2C::Error> {
        self.update_configuration(registers::BANDWIDTHSEL, bandwith::BW_62_5_HZ)
            .await?;
        Ok(true)
    }

    pub async fn ready(&mut self) -> Result<bool, I2C::Error> {
        if self.get_chip_id().await? == STK8321_CHIP_ID {
            return Ok(true);
        }
        Ok(false)
    }

    pub async fn has_new_x(&mut self) -> Result<bool, I2C::Error> {
        let xout1 = self.read_configuration(registers::XOUT1).await?[0];
        // Check if the first bit (bit 7) is set (new data available)
        if (xout1 & 0x80) == 0 {
            return Ok(false); // No new data
        }
        return Ok(true);
    }

    pub async fn has_new_y(&mut self) -> Result<bool, I2C::Error> {
        let yout1 = self.read_configuration(registers::YOUT1).await?[0];
        // Check if the first bit (bit 7) is set (new data available)
        if (yout1 & 0x80) == 0 {
            return Ok(false); // No new data
        }
        return Ok(true);
    }

    pub async fn has_new_z(&mut self) -> Result<bool, I2C::Error> {
        let zout1 = self.read_configuration(registers::ZOUT1).await?[0];
        // Check if the first bit (bit 7) is set (new data available)
        if (zout1 & 0x80) == 0 {
            return Ok(false); // No new data
        }
        return Ok(true);
    }

    pub async fn read_x(&mut self) -> Result<i16, I2C::Error> {
        let xout1 = self.read_configuration(registers::XOUT1).await?[0];
        let xout2 = self.read_configuration(registers::XOUT2).await?[0];

        // Extract the first 4 bits of XOUT1 (mask with 0xF0, then shift right by 4)
        let lsb_val = xout1 >> 4;
        let msb_val = xout2;

        let combined = ((msb_val as u16) << 4) | lsb_val as u16;

        if combined & 0x800 != 0 {
            // Sign extend: set all higher bits to 1
            Ok((combined | 0xF000) as i16)
        } else {
            // Positive number, just cast
            Ok(combined as i16)
        }
    }

    pub async fn read_y(&mut self) -> Result<i16, I2C::Error> {
        let yout1 = self.read_configuration(registers::YOUT1).await?[0];
        let yout2 = self.read_configuration(registers::YOUT2).await?[0];
        // Extract the first 4 bits of XOUT1 (mask with 0xF0, then shift right by 4)
        let lsb_val = yout1 >> 4;
        let msb_val = yout2;

        let combined = ((msb_val as u16) << 4) | lsb_val as u16;

        if combined & 0x800 != 0 {
            // Sign extend: set all higher bits to 1
            Ok((combined | 0xF000) as i16)
        } else {
            // Positive number, just cast
            Ok(combined as i16)
        }
    }

    pub async fn read_z(&mut self) -> Result<i16, I2C::Error> {
        let zout1 = self.read_configuration(registers::ZOUT1).await?[0];
        let zout2 = self.read_configuration(registers::ZOUT2).await?[0];
        // Extract the first 4 bits of XOUT1 (mask with 0xF0, then shift right by 4)
        let lsb_val = zout1 >> 4;
        let msb_val = zout2;

        let combined = ((msb_val as u16) << 4) | lsb_val as u16;

        if combined & 0x800 != 0 {
            // Sign extend: set all higher bits to 1
            Ok((combined | 0xF000) as i16)
        } else {
            // Positive number, just cast
            Ok(combined as i16)
        }
    }

    pub async fn get_chip_id(&mut self) -> Result<u8, I2C::Error> {
        let chip_id_and_revision = self.read_configuration(CHIP_ID).await?;
        Ok(chip_id_and_revision[0])
    }

    async fn read_configuration(&mut self, register: u8) -> Result<[u8; 1], I2C::Error> {
        let mut read_buffer: [u8; 1] = [0; 1];
        self.i2c
            .write_read(self.address, &[register], &mut read_buffer)
            .await?;
        Ok(read_buffer)
    }

    async fn update_configuration(&mut self, register: u8, data: u8) -> Result<bool, I2C::Error> {
        self.i2c.write(self.address, &[register, data]).await?;
        Ok(true)
    }
}
