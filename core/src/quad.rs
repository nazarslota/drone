//! [`Quad`]: one value per motor.

/// One value per motor, named by its place on the frame.
///
/// Arrays go clockwise seen from above, starting at front left.
///
/// ```
/// use drone_core::quad::Quad;
///
/// // Only the front left motor gets throttle.
/// let throttle = Quad {
///     front_left: 0.2,
///     ..Quad::splat(0.0)
/// };
/// assert_eq!(throttle.into_array(), [0.2, 0.0, 0.0, 0.0]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad<T> {
    /// Front left motor.
    pub front_left: T,
    /// Front right motor.
    pub front_right: T,
    /// Rear right motor.
    pub rear_right: T,
    /// Rear left motor.
    pub rear_left: T,
}

impl<T: Copy> Quad<T> {
    /// The same value for every motor.
    pub const fn splat(value: T) -> Self {
        Self {
            front_left: value,
            front_right: value,
            rear_right: value,
            rear_left: value,
        }
    }
}

impl<T> Quad<T> {
    /// The values, clockwise from front left.
    pub fn into_array(self) -> [T; 4] {
        [
            self.front_left,
            self.front_right,
            self.rear_right,
            self.rear_left,
        ]
    }

    /// Mutable references, clockwise from front left.
    pub fn each_mut(&mut self) -> [&mut T; 4] {
        [
            &mut self.front_left,
            &mut self.front_right,
            &mut self.rear_right,
            &mut self.rear_left,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_array_goes_clockwise_from_front_left() {
        let quad = Quad {
            front_left: 1,
            front_right: 2,
            rear_right: 3,
            rear_left: 4,
        };
        assert_eq!(quad.into_array(), [1, 2, 3, 4]);
    }

    #[test]
    fn each_mut_goes_clockwise_from_front_left() {
        let mut quad = Quad::splat(0);
        for (value, number) in quad.each_mut().into_iter().zip(1..) {
            *value = number;
        }
        assert_eq!(quad.into_array(), [1, 2, 3, 4]);
    }
}
