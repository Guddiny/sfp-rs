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
