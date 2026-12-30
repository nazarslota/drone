#![no_std]
#![no_main]

use drone::{logging, motors};
use embassy_executor::Spawner;
use embassy_time::Timer;
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;

// The app descriptor the ESP-IDF bootloader checks before it starts the firmware.
esp_bootloader_esp_idf::esp_app_desc!();

// On a panic: stops the motors, logs the message, then halts (debug) or restarts
// (release) the chip.
drone::panic_handler!(motors::force_stop);

// The macro runs this function as the first task of an Embassy executor.
#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    logging::init(
        peripherals.UART0,
        peripherals.GPIO43,
        peripherals.USB_DEVICE,
        peripherals.GPIO19,
        peripherals.GPIO20,
    );
    logging::startup();

    // The scheduler ticks on this timer. `Timer::after` needs it running.
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    // Nothing sets a throttle yet, so the motors stay stopped.
    let _motors = motors::init(
        peripherals.LEDC,
        peripherals.GPIO1,
        peripherals.GPIO9,
        peripherals.GPIO7,
        peripherals.GPIO4,
    );

    loop {
        Timer::after_secs(1).await;
    }
}
