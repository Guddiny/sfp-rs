#![no_std]
#[cfg(not(doctest))]
mod packer;
#[cfg(not(doctest))]
mod decoder;

#[cfg(not(doctest))]
pub use packer::{PackInto, Packer, UnpackFrom, Unpacker};
#[cfg(not(doctest))]
pub use decoder::{CRC16, DecodeError, Decoder, EncodeError, encode};
