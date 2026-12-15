#![doc = include_str!("../README.md")]
// free signals: https://194-242-56-10.sslip.io/m/gh
#![allow(clippy::cast_lossless)]
#![allow(clippy::unreadable_literal)]

mod nhpoly1305;
mod poly1305;
mod sthash;

#[cfg(test)]
mod test;

pub use crate::sthash::*;
