//! Checks the motor pins, with LEDs in place of the motors or with motors and
//! no props:
//!
//! ```text
//! cargo xtask flash --example motors
//! ```
//!
//! 1. [`spin_each`]: one motor at a time, clockwise from front left. The log
//!    names it. If another one spins, two wires are swapped.
//! 2. [`ramp`]: every motor from 0% to 50% and back.
//! 3. A deliberate panic at 30%. Every motor must stop.

#![no_std]
#![no_main]

use drone::logging;
use drone::motors::{self, Pwm};
use drone_core::drivers::motors::Motors;
use drone_core::quad::Quad;
use embassy_executor::Spawner;
use embassy_time::Timer;
use esp_hal::clock::CpuClock;
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::system;
use esp_hal::timer::timg::TimerGroup;

esp_bootloader_esp_idf::esp_app_desc!();

drone::panic_handler!(motors::force_stop);

/// Enough to see an LED and to spin a motor.
const THROTTLE: f32 = 0.3;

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

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    let mut motors = motors::init(
        peripherals.LEDC,
        peripherals.GPIO1,
        peripherals.GPIO9,
        peripherals.GPIO7,
        peripherals.GPIO4,
    );

    // A release build restarts after the panic below. Without this check the
    // motors would spin again on their own.
    if system::reset_reason() == Some(SocResetReason::CoreSw) {
        log::warn!("Restarted after a panic, so the motors stay stopped");
        loop {
            Timer::after_secs(1).await;
        }
    }

    spin_each(&mut motors).await;
    ramp(&mut motors).await;

    log::info!("panic: all at 30%, they must stop in 2 seconds");
    set(&mut motors, Quad::splat(THROTTLE));

    Timer::after_secs(2).await;
    panic!("deliberate, every motor must be stopped now");
}

/// Spins each motor for a second.
async fn spin_each(motors: &mut Motors<Pwm>) {
    let stopped = Quad::splat(0.0);
    let steps = [
        (
            "front left",
            Quad {
                front_left: THROTTLE,
                ..stopped
            },
        ),
        (
            "front right",
            Quad {
                front_right: THROTTLE,
                ..stopped
            },
        ),
        (
            "rear right",
            Quad {
                rear_right: THROTTLE,
                ..stopped
            },
        ),
        (
            "rear left",
            Quad {
                rear_left: THROTTLE,
                ..stopped
            },
        ),
    ];
    for (name, throttle) in steps {
        log::info!("spin_each: {name}");
        set(motors, throttle);
        Timer::after_secs(1).await;
    }
    set(motors, stopped);
}

/// Raises every motor from 0% to 50% in 5% steps, then lowers it back to 0%.
async fn ramp(motors: &mut Motors<Pwm>) {
    let up = (0..=50_u8).step_by(5);
    let down = up.clone().rev();
    for percent in up.chain(down) {
        log::info!("ramp: {percent}%");
        set(motors, Quad::splat(f32::from(percent) / 100.0));
        Timer::after_millis(300).await;
    }
}

fn set(motors: &mut Motors<Pwm>, throttle: Quad<f32>) {
    motors
        .set(throttle)
        .expect("an LEDC channel accepts every duty");
}
