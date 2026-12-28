#![cfg_attr(not(test), no_std)]

mod axis;
mod board;
mod order;

pub use axis::Neck;
pub use board::{Board, Button, Lines, Press};
pub use order::{Fit, Order};

pub const PAN: f32 = 60.0;
pub const UP: f32 = 15.0;
pub const DOWN: f32 = 8.0;
pub const MOST_ZERO: f32 = 15.0;
pub const NAME: &str = "clank-motors";
pub const USB_ID: (u16, u16) = (0x16c0, 0x27dd);
