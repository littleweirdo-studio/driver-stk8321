#![no_std]
#![no_main]

use driver_stk8321::{registers::CHIP_ID, STK8321, STK8321_CHIP_ID};
use esp_backtrace as _;
use esp_hal::{
    i2c::master::{Config, I2c},
    xtensa_lx_rt::entry,
};
use esp_println::println;
use esp_hal::delay::Delay;

esp_bootloader_esp_idf::esp_app_desc!();

#[entry]
fn main() -> ! {
    // init CPU
    let mut config = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::_240MHz);
    let peripherals = esp_hal::init(config);

    let mut config = Config::default();
    let mut i2c = I2c::new(peripherals.I2C0, config)
        .unwrap()
        .with_sda(peripherals.GPIO47)
        .with_scl(peripherals.GPIO48);

    let mut stk8321 = STK8321::new(i2c);
    let ready = stk8321.ready();
    stk8321.init();
    match ready {
        Ok(true) => println!("STK8321 is ready!"),
        Ok(false) => println!("STK8321 is not ready!"),
        Err(e) => println!("Error checking if STK8321 is ready: {:?}", e),
    }
    loop {
        
          let x = stk8321.read_x().unwrap();

            if (x.abs() > 100) {
                println!("X-axis value: {}", x);
            }

        let y = stk8321.read_y().unwrap();
        if (y.abs() > 100) {
                println!("Y-axis value: {}", y);
            }
    
          

        Delay::new().delay_millis(20);
    }
}
