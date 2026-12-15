//! The library implements the necessary structures and functions to [`encode`]
//! and [`decode`] command
//!
//! # Examples
//!
//! ## Encoding
//! ```no_run
//! use sfp::{EncodeError, PackInto};
//!
//! let mut buf = [0u8; 256];
//! let encoded_size = sfp::encode(RawBytes(&[0x01, 0x02, 0x03]), &mut buf).unwrap();
//!
//!
//! struct RawBytes<'a>(&'a [u8]);
//! impl<'a> PackInto for RawBytes<'a> {
//!    fn pack_into(&self, packer: &mut sfp::Packer) -> core::result::Result<(), EncodeError> {
//!        for b in self.0 {
//!            packer.pack_u8(*b)?;
//!        }
//!
//!        Ok(())
//!    }
//!}
//! ```
//!
//! ## Decoding
//!
//! ```no_run
//!  use sfp::Decoder;
//!
//!  let buf = [0u8; 16];
//!  let mut decoder = Decoder::default();
//!  decoder.feed(&buf).unwrap();
//!
//! for (frame, len) in decoder.by_ref().flatten() {
//!   // handle frame
//! }
//!
//! ```
#![no_std]
mod decoder;
mod packer;

pub use decoder::{CRC16, DecodeError, Decoder, EncodeError, encode};
pub use packer::{PackInto, Packer, UnpackFrom, Unpacker};
