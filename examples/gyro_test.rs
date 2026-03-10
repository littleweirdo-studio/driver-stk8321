#![no_std]
#![no_main]

use driver_stk8321::{registers::CHIP_ID, STK8321, STK8321_CHIP_ID};
use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel, pubsub::PubSubChannel, watch::Watch};
use embassy_time::{Duration, Timer};
use esp_alloc::heap_allocator;
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock, ram,
    system::{Cpu, CpuControl, Stack},
};
use esp_println::println;
use esp_hal::i2c::master::{Config, I2c};
use esp_hal::timer::timg::TimerGroup;
esp_bootloader_esp_idf::esp_app_desc!();




#[esp_rtos::main]
async fn main(spawner: Spawner) {
    // init CPU
    let mut config_cpu = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::_240MHz);
    let mut peripherals = esp_hal::init(config_cpu);
 let timg0 = TimerGroup::new(peripherals.TIMG0);

    esp_rtos::start(timg0.timer0);

    let mut config = Config::default();
    let mut i2c = I2c::new(peripherals.I2C0, config)
        .unwrap()
        .with_sda(peripherals.GPIO47)
        .with_scl(peripherals.GPIO48)
        .into_async();

    let mut stk8321 = STK8321::new(i2c);
    let ready = stk8321.ready().await;
    let _ = stk8321.init().await;
    match ready {
        Ok(true) => println!("STK8321 is ready!"),
        Ok(false) => println!("STK8321 is not ready!"),
        Err(e) => println!("Error checking if STK8321 is ready: {:?}", e),
    }
    loop {
        
          let x = stk8321.read_x().await.unwrap();

            if (x.abs() > 100) {
                println!("X-axis value: {}", x);
            }

        let y = stk8321.read_y().await.unwrap();
        if (y.abs() > 100) {
                println!("Y-axis value: {}", y);
            }
    
          

        Timer::after(Duration::from_millis(20)).await;
    }
}
