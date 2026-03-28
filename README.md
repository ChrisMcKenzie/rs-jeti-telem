# jeti-telem

Rust **`no_std`** helpers for the **JETI model telemetry** protocol (document *JETI Telemetry communication protocol*, English v1.07). The crate encodes and decodes logical frame bytes (CRC-8, EX packets, simple text lines, alarms, Expander escape). It does **not** drive a UART; you wire it to your HAL (9 data bits, odd parity, 2 stop bits, ~9600 baud, half-duplex).

## Features

- **`no_std`**, no heap — suitable for Cortex-M, RISC-V, AVR, and other Rust embedded targets.
- **CRC-8** — Polynomial \(x^8 + x^2 + x + 1\), init `0`, matching the manufacturer reference.
- **EX protocol** — Data, text, and message packets; `pack_int14` / `unpack_int14` aligned with the spec examples.
- **Simple text** — 34-byte Jetibox line (`0xFE` … `0xFF`, `TEXT` prefix).
- **Alarm** — Morse alarm extension; Jetibox button-byte helpers.
- **Expander** — Menu escape (`0x31`).

Optional Cargo feature: `std` (reserved for future `std`-only helpers; default build is `no_std` only).

## Usage

Add to `Cargo.toml`:

```toml
[dependencies]
jeti-telem = { path = ".." } # or version from crates.io when published
```

Example: build an EX data frame and parse it back:

```rust
use jeti_telem::{
    decode_ex_packet, encode_ex_data_packet, ex_variable_slice,
    DataField, DataType, ExDataFieldIter, pack_int14,
};

let mfg = 0xA8A1_u16;
let dev = 0x555D_u16;
let w = pack_int14(1, 1000).to_le_bytes();

let fields = [
    DataField {
        id: 1,
        dtype: DataType::Int14,
        raw: [w[0], w[1], 0, 0, 0],
        raw_len: 2,
    },
    DataField {
        id: 2,
        dtype: DataType::Int14,
        raw: [0x1B, 0x00, 0, 0, 0],
        raw_len: 2,
    },
];

let mut buf = [0u8; 32];
let n = encode_ex_data_packet(0x9F, mfg, dev, &fields, &mut buf).unwrap();

let packet = decode_ex_packet(&buf[..n]).unwrap();
if let Some(var) = ex_variable_slice(packet.post_type) {
    for item in ExDataFieldIter::new(var) {
        let _field = item.unwrap();
    }
}
```

## Building and testing

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```

## Protocol note

The physical layer uses **9-bit** character framing on the bus; this crate works with **8-bit payload bytes** as you would store them after your UART strips parity or maps the ninth bit. Frame length rules follow v1.07 (e.g. full packet size including `0x7E` and `0xNF` separators).

Third-party devices may use manufacturer serial range **`0xA400`–`0xA41F`** in the upper 16-bit serial word; see `SERIAL_MFG_THIRD_PARTY_MIN` / `SERIAL_MFG_THIRD_PARTY_MAX`.

## License

Licensed under either of:

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT License](LICENSE-MIT)

at your option. Unless you state otherwise, contributions are accepted under the same terms (see the Apache-2.0 §5 “Submission of Contributions”).
