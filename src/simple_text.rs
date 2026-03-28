//! Simple text: exactly **34 bytes** — `0xFE`, 32 ASCII payload bytes (high bit set on text),
//! `0xFF`. First four payload bytes are `TEXT` per spec.

/// Total frame length on the wire (8-bit payload view).
pub const SIMPLE_TEXT_LEN: usize = 34;

const START: u8 = 0xFE;
const END: u8 = 0xFF;
const PREFIX: &[u8; 4] = b"TEXT";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimpleTextError {
    BadLength,
    BadStart,
    BadEnd,
    BadPrefix,
    LineTooLong,
}

/// Build a 34-byte simple-text line. `line` is the 32-byte middle section; bytes 0..4 must be `TEXT`.
/// Text characters should have bit 8 set on UART; here we store 7-bit ASCII in `u8` (caller sets MSB in hardware).
pub fn encode_simple_text_line(line: &[u8; 32]) -> [u8; SIMPLE_TEXT_LEN] {
    let mut out = [0u8; SIMPLE_TEXT_LEN];
    out[0] = START;
    out[1..33].copy_from_slice(line);
    out[33] = END;
    out
}

/// Validate and return the 32-byte inner payload (includes leading `TEXT`).
pub fn decode_simple_text_line(frame: &[u8]) -> Result<&[u8; 32], SimpleTextError> {
    if frame.len() != SIMPLE_TEXT_LEN {
        return Err(SimpleTextError::BadLength);
    }
    if frame[0] != START {
        return Err(SimpleTextError::BadStart);
    }
    if frame[33] != END {
        return Err(SimpleTextError::BadEnd);
    }
    if &frame[1..5] != PREFIX.as_slice() {
        return Err(SimpleTextError::BadPrefix);
    }
    Ok(frame[1..33].try_into().unwrap())
}

/// Fill `out` with a valid line: `TEXT` + space-padded `msg` (truncated if longer than 28 bytes).
pub fn format_simple_text_line(msg: &[u8], out: &mut [u8; 32]) -> Result<(), SimpleTextError> {
    out.fill(b' ');
    out[..4].copy_from_slice(PREFIX);
    if msg.len() > 28 {
        return Err(SimpleTextError::LineTooLong);
    }
    out[4..4 + msg.len()].copy_from_slice(msg);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut inner = [b' '; 32];
        inner[..4].copy_from_slice(b"TEXT");
        inner[4..8].copy_from_slice(b"test");
        let frame = encode_simple_text_line(&inner);
        let dec = decode_simple_text_line(&frame).unwrap();
        assert_eq!(dec.as_slice(), &inner);
    }
}
