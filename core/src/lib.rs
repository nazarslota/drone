//! Drone code that doesn't depend on the chip. It reaches hardware through
//! `embedded-hal` traits, so its tests run on your computer.

#![cfg_attr(not(test), no_std)]

pub mod drivers;
pub mod quad;
