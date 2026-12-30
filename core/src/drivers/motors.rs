//! Driver for the four motors.

use embedded_hal::pwm::SetDutyCycle;

use crate::quad::Quad;

/// The four motors, one PWM output each.
///
/// ```
/// use drone_core::drivers::motors::Motors;
/// use drone_core::quad::Quad;
/// # use embedded_hal::pwm::SetDutyCycle;
///
/// # fn example<P: SetDutyCycle>(pwm: Quad<P>) -> Result<(), P::Error> {
/// let mut motors = Motors::new(pwm)?; // every motor stopped
/// motors.set(Quad::splat(0.3))?; // 30% on every motor
/// motors.stop()?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct Motors<P> {
    pwm: Quad<P>,
}

impl<P: SetDutyCycle> Motors<P> {
    /// Takes the PWM outputs and stops every motor.
    ///
    /// # Errors
    ///
    /// See [`Self::set`].
    pub fn new(pwm: Quad<P>) -> Result<Self, P::Error> {
        let mut motors = Self { pwm };
        motors.stop()?;
        Ok(motors)
    }

    /// Sets each motor's throttle, from 0.0 (stopped) to 1.0 (full).
    ///
    /// Values outside the range are clamped, and NaN stops the motor.
    ///
    /// # Errors
    ///
    /// The first error an output returns. The other motors still get their
    /// throttle.
    pub fn set(&mut self, throttle: Quad<f32>) -> Result<(), P::Error> {
        let mut result = Ok(());
        for (pwm, throttle) in self.pwm.each_mut().into_iter().zip(throttle.into_array()) {
            let written = pwm.set_duty_cycle(duty(throttle, pwm.max_duty_cycle()));
            result = result.and(written);
        }
        result
    }

    /// Stops every motor.
    ///
    /// # Errors
    ///
    /// See [`Self::set`].
    pub fn stop(&mut self) -> Result<(), P::Error> {
        self.set(Quad::splat(0.0))
    }
}

/// Converts a throttle to a duty cycle: 0.5 with `max` 1024 gives 512.
fn duty(throttle: f32, max: u16) -> u16 {
    // `clamp` keeps NaN, and `as` turns NaN into 0.
    (throttle.clamp(0.0, 1.0) * f32::from(max)) as u16
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use embedded_hal_mock::eh1::MockError;
    use embedded_hal_mock::eh1::pwm::{Mock, Transaction};

    use super::*;

    /// 10-bit PWM, as in the firmware.
    const MAX: u16 = 1024;

    #[test]
    fn duty_scales_throttle_to_max() {
        assert_eq!(duty(0.0, MAX), 0);
        assert_eq!(duty(0.5, MAX), 512);
        assert_eq!(duty(1.0, MAX), MAX);
    }

    #[test]
    fn duty_clamps_out_of_range_throttle() {
        assert_eq!(duty(-0.5, MAX), 0);
        assert_eq!(duty(1.5, MAX), MAX);
        assert_eq!(duty(f32::NEG_INFINITY, MAX), 0);
        assert_eq!(duty(f32::INFINITY, MAX), MAX);
    }

    #[test]
    fn duty_is_zero_for_nan() {
        assert_eq!(duty(f32::NAN, MAX), 0);
    }

    #[test]
    fn new_stops_every_motor() {
        let motors = Motors::new(Quad {
            front_left: output(&[]),
            front_right: output(&[]),
            rear_right: output(&[]),
            rear_left: output(&[]),
        })
        .unwrap();

        assert_done(motors);
    }

    #[test]
    fn stop_stops_spinning_motors() {
        let half_then_stop = [write(512), write(0)].concat();
        let mut motors = Motors::new(Quad {
            front_left: output(&half_then_stop),
            front_right: output(&half_then_stop),
            rear_right: output(&half_then_stop),
            rear_left: output(&half_then_stop),
        })
        .unwrap();

        motors.set(Quad::splat(0.5)).unwrap();
        motors.stop().unwrap();

        assert_done(motors);
    }

    #[test]
    fn set_sends_each_throttle_to_its_own_motor() {
        let mut motors = Motors::new(Quad {
            front_left: output(&write(128)),
            front_right: output(&write(256)),
            rear_right: output(&write(512)),
            rear_left: output(&write(1024)),
        })
        .unwrap();

        motors
            .set(Quad {
                front_left: 0.125,
                front_right: 0.25,
                rear_right: 0.5,
                rear_left: 1.0,
            })
            .unwrap();

        assert_done(motors);
    }

    #[test]
    fn set_still_reaches_the_other_motors_after_an_error() {
        let error = MockError::Io(ErrorKind::Other);
        let [max, duty] = write(512);
        let mut motors = Motors::new(Quad {
            front_left: output(&[max, duty.with_error(error.clone())]),
            front_right: output(&write(512)),
            rear_right: output(&write(512)),
            rear_left: output(&write(512)),
        })
        .unwrap();

        assert_eq!(motors.set(Quad::splat(0.5)), Err(error));

        assert_done(motors);
    }

    /// What an output sees when [`Motors::set`] writes `duty` to it.
    fn write(duty: u16) -> [Transaction; 2] {
        [
            Transaction::max_duty_cycle(MAX),
            Transaction::set_duty_cycle(duty),
        ]
    }

    /// An output that expects the stop from [`Motors::new`], then `then`.
    fn output(then: &[Transaction]) -> Mock {
        Mock::new(&[&write(0), then].concat())
    }

    /// Fails if an output is still waiting for a transaction.
    fn assert_done(motors: Motors<Mock>) {
        for mut pwm in motors.pwm.into_array() {
            pwm.done();
        }
    }
}
