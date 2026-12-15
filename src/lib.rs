//! The library implements the necessary structures and functions to [`encode`]
//! and [`decode`] command
//!
//! # Examples
//!
//! ## Encoding
//! ```no_run
//! let mut buf = [0u8; 256];
//! let encoded_size = sfp::encode(RawBytes(&[0x01, 0x02, 0x03]), &mut buf).unwrap()
//! ```
//! 
//! ## Decoding
//! 
//! ```no_run
//!  let buf = [0u8; 16];
//!  let mut decoder = Decoder::default();
//!
//!  let size = rx.read(&mut buf).unwrap()
//!  decoder.feed(&data).unwrap();
//!
//!  for out in self.decoder.by_ref() {
//!     match out {
//!         Ok(frame) => { ... },
//!         Err(e) => { ... },
//!     }
//! }
//! ```

#![no_std]
#[cfg(not(doctest))]
mod decoder;
#[cfg(not(doctest))]
mod packer;

#[cfg(not(doctest))]
pub use decoder::{CRC16, DecodeError, Decoder, EncodeError, encode};
#[cfg(not(doctest))]
pub use packer::{PackInto, Packer, UnpackFrom, Unpacker};
