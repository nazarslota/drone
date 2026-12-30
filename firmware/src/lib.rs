//! The parts of the drone firmware. `src/bin/main.rs` wires them together.

#![no_std]

pub mod logging;
pub mod motors;
#[doc(hidden)]
pub mod panic;
