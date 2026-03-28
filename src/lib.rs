//! JETI telemetry framing and payloads (protocol EN v1.07).
//!
//! This crate is **`no_std`** and avoids heap allocation. It is suitable for any
//! target Rust supports (Cortex-M, RISC-V, AVR, etc.) when combined with your
//! HAL’s UART half-duplex driver (9 data bits, odd parity, 2 stop bits, ~9600 baud).
//!
//! ## Layers
//! - [`crc`] — CRC-8 as specified (polynomial x⁸+x²+x+1, init 0).
//! - [`simple_text`] — 34-byte Jetibox display line (`0xFE` … `0xFF`).
//! - [`alarm`] — Morse alarm extension after `0x7E`.
//! - [`ex`] — EX binary/text/message packets (`0x7E` … CRC8).
//! - [`expander`] — Expander menu escape (`0x7E` … `0x31`).
//!
//! ## UART note
//! The physical layer uses **9-bit** frames (bit 8 distinguishes separators from text).
//! This crate works on **payload bytes** (8-bit data); parity/ninth bit handling belongs
//! in your UART layer.

#![no_std]

pub mod alarm;
pub mod crc;
pub mod ex;
pub mod expander;
pub mod simple_text;

pub use alarm::{decode_alarm_packet, encode_alarm_packet, AlarmFlags, AlarmPacket};
pub use crc::{crc8, update_crc};
pub use ex::{
    decode_ex_packet, decode_next_data_field, encode_ex_data_packet, encode_ex_message_packet,
    encode_ex_text_packet, ex_frame_len, ex_variable_slice, find_and_decode_ex_packet,
    merge_type_len, pack_int14, split_type_len, unpack_int14, DataField, DataType, DecodeError,
    ExDataFieldIter, EX_MAX_POST_TYPE_LEN, EX_PREFIX_LEN, SERIAL_MFG_THIRD_PARTY_MAX,
    SERIAL_MFG_THIRD_PARTY_MIN,
    ExMessageClass, ExPacket, ExPacketHeader, ExPacketKind, TextField,
};
pub use expander::{decode_expander_escape, encode_expander_escape};
pub use simple_text::{
    decode_simple_text_line, encode_simple_text_line, SimpleTextError, SIMPLE_TEXT_LEN,
};
