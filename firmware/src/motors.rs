//! Connects the motor driver to the pins. [`init`] sets up PWM, and
//! [`Motors`] sets the throttle.
//!
//! Seen from above, clockwise:
//!
//! | Motor       | GPIO | XIAO pin |
//! | ----------- | ---- | -------- |
//! | Front left  | 1    | D0       |
//! | Front right | 9    | D10      |
//! | Rear right  | 7    | D8       |
//! | Rear left   | 4    | D3       |

use drone_core::drivers::motors::Motors;
use drone_core::quad::Quad;
use esp_hal::gpio::{AnyPin, DriveMode, Level, Output, OutputConfig};
use esp_hal::ledc::channel::{self, Channel, ChannelIFace};
use esp_hal::ledc::timer::{self, Timer, TimerIFace};
use esp_hal::ledc::{LSGlobalClkSource, Ledc, LowSpeed};
use esp_hal::peripherals::{GPIO1, GPIO4, GPIO7, GPIO9, LEDC};
use esp_hal::time::Rate;
use static_cell::StaticCell;

/// Above hearing, so the motors don't whine.
const FREQUENCY: Rate = Rate::from_khz(24);
/// 1024 throttle steps. At 24 kHz the chip can do 11 bits at most.
const RESOLUTION: timer::config::Duty = timer::config::Duty::Duty10Bit;

/// The PWM output of one motor.
pub type Pwm = Channel<'static, LowSpeed>;

/// Starts PWM on the motor pins, every motor stopped.
///
/// # Panics
///
/// If called twice.
pub fn init(
    ledc: LEDC<'static>,
    front_left: GPIO1<'static>,
    front_right: GPIO9<'static>,
    rear_right: GPIO7<'static>,
    rear_left: GPIO4<'static>,
) -> Motors<Pwm> {
    // The channels borrow the timer for as long as the firmware runs.
    static TIMER: StaticCell<Timer<'static, LowSpeed>> = StaticCell::new();

    let mut ledc = Ledc::new(ledc);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

    let timer = TIMER.init(ledc.timer(timer::Number::Timer0));
    timer
        .configure(timer::config::Config {
            duty: RESOLUTION,
            clock_source: timer::LSClockSource::APBClk,
            frequency: FREQUENCY,
        })
        .expect("80 MHz APB divides down to 24 kHz at 10 bits");

    Motors::new(Quad {
        front_left: channel(&ledc, timer, channel::Number::Channel0, front_left.into()),
        front_right: channel(&ledc, timer, channel::Number::Channel1, front_right.into()),
        rear_right: channel(&ledc, timer, channel::Number::Channel2, rear_right.into()),
        rear_left: channel(&ledc, timer, channel::Number::Channel3, rear_left.into()),
    })
    .expect("an LEDC channel accepts every duty")
}

/// Takes the motor pins away from PWM and holds them low. Pass it to
/// [`panic_handler!`](crate::panic_handler): PWM keeps running after a panic.
///
/// The motors stay off until the chip restarts.
pub fn force_stop() {
    // SAFETY: at worst another owner of a pin loses control of it, and the
    // motor stops.
    let pins: [AnyPin<'static>; 4] = unsafe {
        [
            GPIO1::steal().into(),
            GPIO9::steal().into(),
            GPIO7::steal().into(),
            GPIO4::steal().into(),
        ]
    };
    // The pins stay low after the outputs are dropped.
    _ = pins.map(|pin| Output::new(pin, Level::Low, OutputConfig::default()));
}

/// Connects one LEDC channel to `pin`, at 0% duty.
fn channel(
    ledc: &Ledc<'static>,
    timer: &'static Timer<'static, LowSpeed>,
    number: channel::Number,
    pin: AnyPin<'static>,
) -> Pwm {
    let mut channel = ledc.channel(number, pin);
    channel
        .configure(channel::config::Config {
            timer,
            duty_pct: 0,
            drive_mode: DriveMode::PushPull,
        })
        .expect("the timer is configured and 0% is a valid duty");
    channel
}
