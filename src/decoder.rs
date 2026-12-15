//! Frame encoding and streaming decoding for the VESC wire protocol.
//!
//! Outgoing messages are serialized with [`encode`] (payload, CRC-16, COBS,
//! zero end marker) and incoming byte streams are turned back into complete
//! frames by [`Decoder`].

use cobs_codec_rs::cobs;

use crate::packer::{PackInto, Packer};

/// Zero byte that terminates every COBS-encoded frame on the wire.
pub const END_FRAME_MARKER: u8 = 0x00;

/// Smallest decoded frame length the [`Decoder`] will yield.
///
/// Shorter frames are discarded during decoding.
pub const MIN_FRAME_SIZE: usize = 3;

/// CRC-16/MODBUS instance used to checksum outgoing and incoming frames.
pub const CRC16: crc::Crc<u16> = crc::Crc::<u16>::new(&crc::CRC_16_MODBUS);

#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum EncodeError {
    BufferTooSmall,
}

#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum DecodeError {
    MessageTooLarge(usize),
    IncompleteData,
    ChecksumMismatch { expected: u16, actual: u16 },
    UnknownPacket { id: u8 },
    InvalidFrame,
    CobsDecodeError,
    ZeroByte(usize),
    Truncated(usize),
    OutputTooSmall,
    FrameTooLong(usize),
    CobsDecodeErrorCrcArr,
    MessageTooShort,
}

/// A streaming frame decoder for the wire protocol.
///
/// The decoder owns a fixed-size buffer that collects incoming bytes. Callers
/// push raw data with [`feed`](Self::feed) and then pull decoded frames
/// through [`Iterator::next`]. It keeps track of unread data, compacts the
/// buffer when space is needed, locates the zero end marker, COBS-decodes each
/// frame and optionally verifies its CRC.
///
/// Decoded frames are returned as `(frame, len)`, where `frame` is a fixed
/// `[u8; N]` array padded with `0xFF` beyond `len` decoded bytes.
pub struct Decoder<const N: usize = 512> {
    buff: [u8; N],
    rpos: usize,
    wpos: usize,
}

impl Default for Decoder<512> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Decoder<N> {
    pub fn new() -> Self {
        Self {
            buff: [0xFF; N],
            rpos: 0,
            wpos: 0,
        }
    }

    /// Appends incoming bytes to the decoder's buffer.
    ///
    /// Already processed bytes are compacted away when the free tail is too
    /// small for `data`. The return value is the number of bytes actually
    /// copied; if it is less than `data.len()`, the caller must feed the
    /// remainder on a later call.
    ///
    /// Returns [`DecodeError::MessageTooLarge`] and resets the buffer if a
    /// single message cannot fit even after compaction.
    pub fn feed(&mut self, data: &[u8]) -> Result<usize, DecodeError> {
        // buf:  [xxxxx|yyyyyyy|.........]
        //       ^     ^       ^        ^
        //       0   rpos    wpos      buf.len()
        // [0..rpos)     - already processed
        // [rpos..wpos]  - received but not processed (real data)
        // (wpos..len]   - free space

        let capacity = self.buff.len();
        let free_tail = capacity.saturating_sub(self.wpos);

        // Compacting: shift data to already processed place (xxxx)
        if data.len() > free_tail && self.rpos > 0 {
            self.buff.copy_within(self.rpos..self.wpos, 0);
            self.wpos = self.wpos.saturating_sub(self.rpos);
            self.rpos = 0;
        }

        // One message can't be places into buffer
        if self.wpos == capacity {
            self.rpos = 0;
            self.wpos = 0;
            return Err(DecodeError::MessageTooLarge(data.len()));
        }

        let copied = data.len().min(capacity - self.wpos);
        self.buff[self.wpos..self.wpos + copied].copy_from_slice(&data[..copied]);
        self.wpos += copied;

        Ok(copied)
    }
}

impl<const N: usize> core::iter::Iterator for Decoder<N> {
    type Item = Result<([u8; N], usize), DecodeError>;

    /// Attempts to extract the next complete frame from the buffered data.
    ///
    /// Scans forward for [`END_FRAME_MARKER`], COBS-decodes everything before
    /// it into a fresh `0xFF`-initialized frame buffer, removes the consumed
    /// bytes from the buffer, and returns the decoded frame together with its
    /// length. Frames shorter than [`MIN_FRAME_SIZE`] are skipped silently.
    ///
    /// Returns `Some(Err(..))` for COBS failures or CRC mismatches (when the
    /// `validate_crc` feature is enabled), and `None` when no complete frame
    /// is buffered yet.
    fn next(&mut self) -> Option<Self::Item> {
        while self.rpos < self.wpos {
            if self.buff[self.rpos] == END_FRAME_MARKER {
                // Frame: buff[0..=rpos], including marker
                let mut frame: [u8; N] = [0xFF; N];

                if self.rpos > frame.len() {
                    return Some(Err(DecodeError::MessageTooLarge(frame.len())));
                }

                let frame_len = cobs::decode(&self.buff[..self.rpos], &mut frame);

                let processed = self.rpos + 1;
                self.buff.copy_within(processed..self.wpos, 0);
                self.wpos = self.wpos.saturating_sub((processed).max(1)); // max(1) cover case when rpos is 0. It protects from `wpos = wpos - 0`
                self.rpos = 0;

                let Ok(len) = frame_len else {
                    return match frame_len.err().unwrap() {
                        cobs_codec_rs::DecodeError::ZeroByte { index } => {
                            Some(Err(DecodeError::ZeroByte(index)))
                        }
                        cobs_codec_rs::DecodeError::Truncated { index } => {
                            Some(Err(DecodeError::Truncated(index)))
                        }
                        cobs_codec_rs::DecodeError::OutputTooSmall => {
                            Some(Err(DecodeError::OutputTooSmall))
                        }
                        cobs_codec_rs::DecodeError::FrameTooLong { len } => {
                            Some(Err(DecodeError::FrameTooLong(len)))
                        }
                        _ => Some(Err(DecodeError::CobsDecodeError)),
                    };
                };

                if len < MIN_FRAME_SIZE {
                    continue;
                }

                #[cfg(feature = "validate_crc")]
                {
                    if let Err(e) = validate_crc(&frame[..len]) {
                        return Some(Err(e));
                    }
                }

                return Some(Ok((frame, frame_len.unwrap())));
            }
            self.rpos += 1;
        }

        None
    }
}

/// Serializes `command` into a complete wire frame.
///
/// The command is packed into a temporary buffer, a big-endian CRC-16 is
/// appended, the result is COBS-encoded into `buf`, and a trailing
/// [`END_FRAME_MARKER`] is written. Returns the total number of bytes written,
/// including the marker.
///
/// `buf` must be large enough for the COBS-encoded payload plus the marker.
/// Returns [`EncodeError::BufferTooSmall`] if packing the command or its CRC
/// runs out of temporary buffer space.
pub fn encode<P: PackInto, const BUF: usize>(
    command: P,
    buf: &mut [u8; BUF],
) -> Result<usize, EncodeError> {
    let mut cobs = [0u8; BUF];
    let mut packer = Packer::new(&mut cobs);

    command.pack_into(&mut packer)?;
    let crc = CRC16.checksum(&packer.buf[..packer.pos]);
    packer.pack_u16(crc)?;

    let cobs_size = cobs::encode(&packer.buf[..packer.pos], buf);
    // Append End-Frame
    buf[cobs_size] = END_FRAME_MARKER;

    Ok(cobs_size + 1)
}

fn validate_crc(frame: &[u8]) -> Result<(), DecodeError> {
    let crc_frame = frame
        .last_chunk::<2>()
        .ok_or(DecodeError::CobsDecodeErrorCrcArr)?;

    let actual_crc = CRC16.checksum(&frame[..frame.len().saturating_sub(2)]);
    let received_crc = u16::from_be_bytes(*crc_frame);

    match actual_crc == received_crc {
        true => Ok(()),
        false => Err(DecodeError::ChecksumMismatch {
            expected: received_crc,
            actual: actual_crc,
        }),
    }
}
