#![no_std]
#![no_main]

use core::hint;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};

use drone::logging;
use embassy_executor::Spawner;
use embassy_time::Timer;
use esp_hal::clock::CpuClock;
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::{clock, efuse, system};

// The app descriptor the ESP-IDF bootloader checks before it starts the firmware.
esp_bootloader_esp_idf::esp_app_desc!();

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
    log_startup();

    // The scheduler ticks on this timer. `Timer::after` needs it running.
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    loop {
        Timer::after_secs(1).await;
    }
}

/// Set by the first panic. If printing the message panics again, the second
/// call skips the print instead of recursing until the stack overflows.
static PANICKING: AtomicBool = AtomicBool::new(false);

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    if !PANICKING.swap(true, Ordering::Relaxed) {
        log::error!("{info}");
    }

    // Debug build: stop here so the message stays on screen.
    if cfg!(debug_assertions) {
        loop {
            hint::spin_loop();
        }
    }
    // Release build: restart the chip so the device recovers on its own.
    system::software_reset()
}

/// Logs what runs on the chip and why it (re)started.
fn log_startup() {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    log::info!(
        "{} {} ({}, {profile})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("GIT_SHA"),
    );

    let revision = efuse::chip_revision();
    log::info!(
        "ESP32-S3 rev {}.{}, CPU {}, MAC {}",
        revision.major,
        revision.minor,
        clock::cpu_clock(),
        efuse::base_mac_address(),
    );

    // Not power on: a release panic, a watchdog or a brownout.
    match system::reset_reason() {
        Some(SocResetReason::ChipPowerOn) => log::info!("Reset: power on"),
        Some(reason) => log::warn!("Reset: {reason:?}"),
        None => log::warn!("Reset: unknown"),
    }
}
