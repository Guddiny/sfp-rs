use googletest::prelude::*;
use sfp::{Decoder, EncodeError, PackInto};

#[test]
fn decode_all_valid_frames() {
    // Arrange
    let mut buff: Vec<(Vec<u8>, usize)> = Vec::new();
    let data = [
        0x05, 0x01, 0x02, 0xE1, 0x81, 0x00, // Frame
        0x08, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38, 0x00, // Frame
    ];

    let mut decoder = Decoder::default();

    // Act
    decoder.feed(&data).unwrap();
    for (frame, len) in decoder.by_ref().flatten() {
        buff.push((frame[..len].to_vec(), len));
    }

    // Assert
    assert_that!(buff.len(), eq(2));
    assert_true!(buff.contains(&(vec![0x01, 0x02, 0xE1, 0x81], 4)));
    assert_true!(buff.contains(&(vec![0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38], 7)));
}

#[test]
fn decode_ignore_noise() {
    // Arrange
    let mut buff: Vec<(Vec<u8>, usize)> = Vec::new();
    let data = [
        0x00, // Noise
        0x00, 0x00, // Noise
        0x00, 0x00, 0x00, // Noise
        0x05, 0x01, 0x02, 0xE1, 0x81, 0x00, // Frame
        0x00, 0x00, 0x00, 0x00, // Noise
        0x00, 0x00, 0x00, 0x00, 0x00, // Noise
        0x01, 0x0, // Noise
        0x08, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38, 0x00, // Frame
    ];

    let mut decoder = Decoder::default();

    // Act
    decoder.feed(&data).unwrap();
    for (frame, len) in decoder.by_ref().flatten() {
        buff.push((frame[..len].to_vec(), len));
    }

    // Assert
    assert_that!(buff.len(), eq(2));
    assert_true!(buff.contains(&(vec![0x01, 0x02, 0xE1, 0x81], 4)));
    assert_true!(buff.contains(&(vec![0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38], 7)));
}

#[test]
fn decode_ignore_frames_with_invalid_crc() {
    // Arrange
    let mut buff: Vec<(Vec<u8>, usize)> = Vec::new();
    let data = [
        0x05, 0x01, 0x02, 0xE1, 0x81, 0x00, // Frame OK
        0x05, 0x11, 0x22, 0xDD, 0xFF, 0x00, // Frame Invalid CRC
        0x08, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38, 0x00, // Frame OK
    ];

    let mut decoder = Decoder::default();

    // Act
    decoder.feed(&data).unwrap();
    for (frame, len) in decoder.by_ref().flatten() {
        buff.push((frame[..len].to_vec(), len));
    }

    // Assert
    assert_that!(buff.len(), eq(2));
    assert_true!(buff.contains(&(vec![0x01, 0x02, 0xE1, 0x81], 4)));
    assert_true!(buff.contains(&(vec![0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38], 7)));
}

#[test]
fn decode_few_frames_in_a_sequence() {
    // Arrange
    let mut buff: Vec<(Vec<u8>, usize)> = Vec::new();
    let data1 = [
        0x05, 0x01, 0x02, 0xE1, 0x81, 0x00, // Frame OK
    ];

    let data2 = [
        0x08, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38, 0x00, // Frame OK
    ];

    let mut decoder = Decoder::default();

    // Act
    decoder.feed(&data1).unwrap();
    for output in decoder.by_ref() {
        if let Ok((frame, len)) = output {
            buff.push((frame[..len].to_vec(), len));
        } else {
            println!("{:?}", output.err().unwrap());
        }
    }

    decoder.feed(&data2).unwrap();
    for output in decoder.by_ref() {
        if let Ok((frame, len)) = output {
            buff.push((frame[..len].to_vec(), len));
        } else {
            println!("{:?}", output.err().unwrap());
        }
    }

    // Assert
    assert_that!(buff.len(), eq(2));
    assert_true!(buff.contains(&(vec![0x01, 0x02, 0xE1, 0x81], 4)));
    assert_true!(buff.contains(&(vec![0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38], 7)));
}

#[test]
fn decode_one_frames_from_multiple_buffers() {
    // Arrange
    let mut buff: Vec<(Vec<u8>, usize)> = Vec::new();
    let data1 = [
        0x08, 0xB1, 0xB2, 0xB3, 0xB4, // Frame OK
    ];

    let data2 = [
        0xB5, 0x32, 0x38, 0x00, // Frame OK
    ];

    let mut decoder = Decoder::default();

    // Act
    decoder.feed(&data1).unwrap();
    for output in decoder.by_ref() {
        if let Ok((frame, len)) = output {
            buff.push((frame[..len].to_vec(), len));
        } else {
            println!("{:?}", output.err().unwrap());
        }
    }

    decoder.feed(&data2).unwrap();
    for output in decoder.by_ref() {
        if let Ok((frame, len)) = output {
            buff.push((frame[..len].to_vec(), len));
        } else {
            println!("{:?}", output.err().unwrap());
        }
    }

    // Assert
    assert_that!(buff.len(), eq(1));
    assert_true!(buff.contains(&(vec![0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0x32, 0x38], 7)));
}

#[test]
fn encode_cobs_frame_with_crc() {
    // Arrange
    let mut buf = [0u8; 256];

    // Act
    let encoded_size = sfp::encode(RawBytes(&[0x01, 0x02, 0x03]), &mut buf).unwrap();

    // Assert
    assert_that!(
        &buf[..encoded_size],
        eq([0x06, 0x01, 0x02, 0x03, 0x61, 0x61, 0x00])
    );
}

struct RawBytes<'a>(&'a [u8]);
impl<'a> PackInto for RawBytes<'a> {
    fn pack_into(&self, packer: &mut sfp::Packer) -> core::result::Result<(), EncodeError> {
        for b in self.0 {
            packer.pack_u8(*b)?;
        }

        Ok(())
    }
}
