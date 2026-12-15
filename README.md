# Simple Frame Protocol
A `no-std/no-alloc` Rust implementation of Simple Frame Protocol based on COBS.
It good fits for embedded systems and robotics.

> [!NOTE]
>
> The implementation is heavenly inspired from https://github.com/ikalnytskyi/vesc-rs

# Installation
Add this to your Cargo.toml:
```toml
[dependencies]
sfp = { git = "https://github.com/Guddiny/sfp-rs", tag = "0.1.0" }
```

# Frame structure
The minimum frame consists of `3 bytes (Command + 0 byte payload + 2 bytes of CRC16)` wrapped in COBS format.
```
COBS ( CMD | PAYLOAD | CRC_H | CRC_L ) 0x00
```
Notes: 
- Frames that are shorter - will be automatically discarded without any additional messages or errors.
- Frames with invalid CRC - will be discarded with corresponding error
- Frame that are bigger than buffer (512 bytes by default) - will be discarded wit corresponding error

# Usage

### Encode
```rust
let mut buf = [0u8; 256];
let encoded_size = sfp::encode(RawBytes(&[0x01, 0x02, 0x03]), &mut buf).unwrap();
```

### Decode
```rust
 let buf = [0u8; 16];
 let mut decoder = Decoder::default();

 let size = rx.read(&mut buf).unwrap()
 decoder.feed(&data).unwrap();

 for out in self.decoder.by_ref() {
    match out {
        Ok(frame) => { ... },
        Err(e) => { ... },
    }
}

```

# License
This project is licensed under the [MIT license](LICENSE).
