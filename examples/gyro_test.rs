#![no_std]
#![no_main]

use driver_stk8321::STK8321;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::i2c::master::{Config, I2c};
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;
esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    let config_cpu = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::_240MHz);
    let peripherals = esp_hal::init(config_cpu);
    let timg0 = TimerGroup::new(peripherals.TIMG0);

    esp_rtos::start(timg0.timer0);

    let i2c = I2c::new(peripherals.I2C0, Config::default())
        .unwrap()
        .with_sda(peripherals.GPIO47)
        .with_scl(peripherals.GPIO48)
        .into_async();

    let mut stk8321 = STK8321::new(i2c);
    if let Err(e) = stk8321.init().await {
        println!("Failed to initialize STK8321: {:?}", e);
        return;
    }
    match stk8321.is_ready().await {
        Ok(true) => println!("STK8321 is ready!"),
        Ok(false) => println!("STK8321 is not ready!"),
        Err(e) => println!("Error checking if STK8321 is ready: {:?}", e),
    }
    loop {
        match stk8321.read_x().await {
            Ok(x) if x.abs() > 100 => println!("X-axis value: {}", x),
            Ok(_) => {}
            Err(e) => {
                println!("Failed to read X axis: {:?}", e);
                break;
            }
        }

        match stk8321.read_y().await {
            Ok(y) if y.abs() > 100 => println!("Y-axis value: {}", y),
            Ok(_) => {}
            Err(e) => {
                println!("Failed to read Y axis: {:?}", e);
                break;
            }
        }

        Timer::after(Duration::from_millis(20)).await;
    }
}
