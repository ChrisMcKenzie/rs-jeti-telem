//! EX protocol: `0x7E`, `0xNF`, then `L` bytes after the type/length octet.
//! `L` (6 bits) includes the trailing CRC byte. CRC-8 is computed over the type/length octet
//! and all bytes up to (but not including) that CRC byte.

use crate::crc::crc8;

/// Second-byte marker pattern (`0x?F`); exact high nibble is bus-specific.
pub const EX_BYTE2_MASK_LO: u8 = 0x0F;
pub const EX_BYTE2_PATTERN_LO: u8 = 0x0F;

/// Third-party manufacturer id range for the **upper** serial word (per v1.07).
pub const SERIAL_MFG_THIRD_PARTY_MIN: u16 = 0xA400;
pub const SERIAL_MFG_THIRD_PARTY_MAX: u16 = 0xA41F;

/// Maximum `L` (bytes after the type/length octet). Spec v1.07: whole packet ≤ 29 B including `0x7E` and `0xNF` → `L` ≤ 27.
pub const EX_MAX_POST_TYPE_LEN: usize = 27;

/// EX packet kinds (2-bit type field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ExPacketKind {
    Text = 0,
    Data = 1,
    Message = 2,
    Reserved = 3,
}

impl ExPacketKind {
    pub fn from_u2(bits: u8) -> Option<Self> {
        match bits & 3 {
            0 => Some(Self::Text),
            1 => Some(Self::Data),
            2 => Some(Self::Message),
            3 => Some(Self::Reserved),
            _ => None,
        }
    }
}

/// Sensor value types from the spec (lower nibble of the id/type byte in data packets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DataType {
    Int6 = 0,
    Int14 = 1,
    Int14R2 = 2,
    Int14R3 = 3,
    Int22 = 4,
    Int22TimeDate = 5,
    Int22R6 = 6,
    Int22R7 = 7,
    Int30 = 8,
    Int30Gps = 9,
    Int30R10 = 10,
    Int30R11 = 11,
    Int38R12 = 12,
    Int38R13 = 13,
    Int38R14 = 14,
    Int38R15 = 15,
}

impl DataType {
    pub fn from_nibble(n: u8) -> Self {
        match n & 0x0F {
            0 => Self::Int6,
            1 => Self::Int14,
            2 => Self::Int14R2,
            3 => Self::Int14R3,
            4 => Self::Int22,
            5 => Self::Int22TimeDate,
            6 => Self::Int22R6,
            7 => Self::Int22R7,
            8 => Self::Int30,
            9 => Self::Int30Gps,
            10 => Self::Int30R10,
            11 => Self::Int30R11,
            12 => Self::Int38R12,
            13 => Self::Int38R13,
            14 => Self::Int38R14,
            _ => Self::Int38R15,
        }
    }

    /// Wire length in bytes for this type’s payload word (per v1.07 sizing table).
    pub fn payload_len(self) -> usize {
        match self {
            DataType::Int6 => 1,
            DataType::Int14 | DataType::Int14R2 | DataType::Int14R3 => 2,
            DataType::Int22
            | DataType::Int22TimeDate
            | DataType::Int22R6
            | DataType::Int22R7 => 3,
            DataType::Int30
            | DataType::Int30Gps
            | DataType::Int30R10
            | DataType::Int30R11 => 4,
            DataType::Int38R12
            | DataType::Int38R13
            | DataType::Int38R14
            | DataType::Int38R15 => 5,
        }
    }
}

/// Message class (3 bits in message packets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ExMessageClass {
    Informative = 0,
    Status = 1,
    Warning = 2,
    RecoverableError = 3,
    NonrecoverableError = 4,
    Reserved5 = 5,
    Reserved6 = 6,
    Reserved7 = 7,
}

impl ExMessageClass {
    pub fn from_u3(bits: u8) -> Self {
        match bits & 7 {
            0 => Self::Informative,
            1 => Self::Status,
            2 => Self::Warning,
            3 => Self::RecoverableError,
            4 => Self::NonrecoverableError,
            5 => Self::Reserved5,
            6 => Self::Reserved6,
            _ => Self::Reserved7,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExPacketHeader {
    pub kind: ExPacketKind,
    /// Serial number high (manufacturer / product id), little-endian in frame.
    pub serial_mfg: u16,
    /// Serial number low (device id), little-endian in frame.
    pub serial_dev: u16,
}

/// One data field after the fixed EX header (identifier nibble + type nibble + raw words).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataField {
    pub id: u8,
    pub dtype: DataType,
    /// Little-endian bytes of the value (`dtype.payload_len()` bytes).
    pub raw: [u8; 5],
    pub raw_len: u8,
}

/// Decoded text label entry (identifier + label + unit slices into the packet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextField<'a> {
    pub id: u8,
    pub label: &'a [u8],
    pub unit: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    TooShort,
    BadStart,
    BadExMarker,
    LengthExceeded,
    CrcMismatch { expected: u8, got: u8 },
    Truncated,
    BadTextLayout,
    BadMessageLayout,
}

/// Parsed EX frame referencing `buf` (no allocation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExPacket<'a> {
    pub header: ExPacketHeader,
    /// The type/length octet (`0x7E` / `0xNF` are not included).
    pub type_len: u8,
    /// `L` bytes immediately after `type_len`: serial (4) + reserved + body + CRC.
    pub post_type: &'a [u8],
}

/// Split `type_len` octet from spec.
#[inline]
pub fn split_type_len(byte: u8) -> (ExPacketKind, u8) {
    let kind = ExPacketKind::from_u2(byte >> 6).unwrap_or(ExPacketKind::Reserved);
    let len = byte & 0x3F;
    (kind, len)
}

#[inline]
pub fn merge_type_len(kind: ExPacketKind, post_type_len: u8) -> u8 {
    ((kind as u8) & 3) << 6 | (post_type_len & 0x3F)
}

/// Pack **positive** int14-style values as in the PDF speed example (`decimal_places` 0–3).
#[inline]
pub fn pack_int14(decimal_places: u8, mantissa: u16) -> u16 {
    let dec = (decimal_places & 3) as u16;
    let m = mantissa & 0x1FFF;
    (dec << 13) | m
}

/// Unpack int14-style word (sign in bit 15, decimal in bits 13–14, mantissa in bits 0–12).
#[inline]
pub fn unpack_int14(word_le: u16) -> (bool, u8, u16) {
    let sign = (word_le >> 15) & 1 != 0;
    let dec = ((word_le >> 13) & 3) as u8;
    let m = word_le & 0x1FFF;
    (sign, dec, m)
}

/// Bytes after the type/length octet before variable payload: serial (4) + reserved (1).
pub const EX_PREFIX_LEN: usize = 5;

/// Total frame length: `0x7E` + `0xNF` + type/length + **`L` bytes** (`L` from lower 6 bits of type/length).
#[inline]
pub fn ex_frame_len(post_type_len: u8) -> Option<usize> {
    let l = post_type_len as usize;
    if l > EX_MAX_POST_TYPE_LEN {
        return None;
    }
    Some(3 + l)
}

/// Decode EX packet starting at `buf[0] == 0x7E`. Returns payload view and header.
pub fn decode_ex_packet(buf: &[u8]) -> Result<ExPacket<'_>, DecodeError> {
    if buf.len() < 3 {
        return Err(DecodeError::TooShort);
    }
    if buf[0] != 0x7E {
        return Err(DecodeError::BadStart);
    }
    if buf[1] & EX_BYTE2_MASK_LO != EX_BYTE2_PATTERN_LO {
        return Err(DecodeError::BadExMarker);
    }
    let type_len = buf[2];
    let (kind, l) = split_type_len(type_len);
    let l = l as usize;
    if l > EX_MAX_POST_TYPE_LEN {
        return Err(DecodeError::LengthExceeded);
    }
    let total = 3 + l;
    if buf.len() < total {
        return Err(DecodeError::TooShort);
    }
    let post_type = &buf[3..3 + l];
    if post_type.len() < 2 {
        return Err(DecodeError::Truncated);
    }
    let crc_expected = post_type[post_type.len() - 1];
    let got = crc8(&buf[2..3 + l - 1]);
    if got != crc_expected {
        return Err(DecodeError::CrcMismatch {
            expected: crc_expected,
            got,
        });
    }
    if post_type.len() < EX_PREFIX_LEN {
        return Err(DecodeError::Truncated);
    }
    let serial_mfg = u16::from_le_bytes([post_type[0], post_type[1]]);
    let serial_dev = u16::from_le_bytes([post_type[2], post_type[3]]);
    let header = ExPacketHeader {
        kind,
        serial_mfg,
        serial_dev,
    };
    let _ = post_type[4];
    Ok(ExPacket {
        header,
        type_len,
        post_type,
    })
}

/// Scan for `0x7E` and decode the first complete EX frame.
pub fn find_and_decode_ex_packet(buf: &[u8]) -> Option<(&[u8], ExPacket<'_>)> {
    let i = buf.iter().position(|&b| b == 0x7E)?;
    let rest = &buf[i..];
    if rest.len() < 3 {
        return None;
    }
    let l = rest[2] & 0x3F;
    let len = ex_frame_len(l)?;
    if rest.len() < len {
        return None;
    }
    let pkt = decode_ex_packet(rest).ok()?;
    Some((&rest[..len], pkt))
}

/// Encode EX **data** packet. `fields` writes id/type bytes and value payloads.
/// `out` must hold at least `3 + L` bytes; returns total length written.
pub fn encode_ex_data_packet(
    nf_second: u8,
    serial_mfg: u16,
    serial_dev: u16,
    fields: &[DataField],
    out: &mut [u8],
) -> Result<usize, DecodeError> {
    let mut body = [0u8; 32];
    let mut n = 0usize;
    for f in fields {
        if n + 1 + f.raw_len as usize > body.len() {
            return Err(DecodeError::LengthExceeded);
        }
        body[n] = ((f.id & 0x0F) << 4) | (f.dtype as u8 & 0x0F);
        n += 1;
        let pl = f.dtype.payload_len();
        if f.raw_len as usize != pl {
            return Err(DecodeError::Truncated);
        }
        body[n..n + pl].copy_from_slice(&f.raw[..pl]);
        n += pl;
    }
    encode_ex_tail(
        nf_second,
        ExPacketKind::Data,
        serial_mfg,
        serial_dev,
        &body[..n],
        out,
    )
}

/// Encode one text field (identifier, label, unit) + trailing CRC region builder.
pub fn encode_ex_text_packet(
    nf_second: u8,
    serial_mfg: u16,
    serial_dev: u16,
    field: TextField<'_>,
    out: &mut [u8],
) -> Result<usize, DecodeError> {
    if field.label.len() > 31 || field.unit.len() > 7 {
        return Err(DecodeError::BadTextLayout);
    }
    let x = field.label.len() as u8;
    let y = field.unit.len() as u8;
    let desc_unit = (x << 3) | (y & 7);
    let mut body = [0u8; 32];
    let mut n = 0usize;
    body[n] = field.id;
    n += 1;
    body[n] = desc_unit;
    n += 1;
    body[n..n + field.label.len()].copy_from_slice(field.label);
    n += field.label.len();
    body[n..n + field.unit.len()].copy_from_slice(field.unit);
    n += field.unit.len();
    encode_ex_tail(
        nf_second,
        ExPacketKind::Text,
        serial_mfg,
        serial_dev,
        &body[..n],
        out,
    )
}

/// UTF-8 message body (caller ensures length ≤ 31).
pub fn encode_ex_message_packet(
    nf_second: u8,
    serial_mfg: u16,
    serial_dev: u16,
    message_type: u8,
    class: ExMessageClass,
    msg_utf8: &[u8],
    out: &mut [u8],
) -> Result<usize, DecodeError> {
    if msg_utf8.len() > 31 {
        return Err(DecodeError::BadMessageLayout);
    }
    let meta = ((class as u8) & 7) << 5 | ((msg_utf8.len() as u8) & 0x1F);
    let mut body = [0u8; 34];
    let mut n = 0usize;
    body[n] = message_type;
    n += 1;
    body[n] = meta;
    n += 1;
    body[n..n + msg_utf8.len()].copy_from_slice(msg_utf8);
    n += msg_utf8.len();
    encode_ex_tail(
        nf_second,
        ExPacketKind::Message,
        serial_mfg,
        serial_dev,
        &body[..n],
        out,
    )
}

/// Serial (4) + reserved (1) + variable body, excluding CRC.
#[inline]
pub fn ex_variable_slice(post_type: &[u8]) -> Option<&[u8]> {
    if post_type.len() < EX_PREFIX_LEN + 1 {
        return None;
    }
    Some(&post_type[EX_PREFIX_LEN..post_type.len() - 1])
}

/// Walk EX **data** variable payload (`post_type` from [`decode_ex_packet`]).
#[derive(Clone, Debug)]
pub struct ExDataFieldIter<'a> {
    rest: &'a [u8],
}

impl<'a> ExDataFieldIter<'a> {
    #[inline]
    pub fn new(variable_payload: &'a [u8]) -> Self {
        Self { rest: variable_payload }
    }
}

/// Parse one data field; returns field and remaining slice.
pub fn decode_next_data_field(input: &[u8]) -> Result<(DataField, &[u8]), DecodeError> {
    if input.is_empty() {
        return Err(DecodeError::Truncated);
    }
    let id_ty = input[0];
    let id = id_ty >> 4;
    let dtype = DataType::from_nibble(id_ty);
    let pl = dtype.payload_len();
    if input.len() < 1 + pl {
        return Err(DecodeError::Truncated);
    }
    let mut raw = [0u8; 5];
    raw[..pl].copy_from_slice(&input[1..1 + pl]);
    let field = DataField {
        id,
        dtype,
        raw,
        raw_len: pl as u8,
    };
    Ok((field, &input[1 + pl..]))
}

impl<'a> Iterator for ExDataFieldIter<'a> {
    type Item = Result<DataField, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.is_empty() {
            return None;
        }
        match decode_next_data_field(self.rest) {
            Ok((f, rem)) => {
                self.rest = rem;
                Some(Ok(f))
            }
            Err(e) => {
                self.rest = &[];
                Some(Err(e))
            }
        }
    }
}

fn encode_ex_tail(
    nf_second: u8,
    kind: ExPacketKind,
    serial_mfg: u16,
    serial_dev: u16,
    variable: &[u8],
    out: &mut [u8],
) -> Result<usize, DecodeError> {
    let l = EX_PREFIX_LEN
        .checked_add(variable.len())
        .and_then(|n| n.checked_add(1))
        .ok_or(DecodeError::LengthExceeded)?;
    if l > EX_MAX_POST_TYPE_LEN {
        return Err(DecodeError::LengthExceeded);
    }
    let l_u8 = l as u8;
    let total = 3 + l;
    if out.len() < total {
        return Err(DecodeError::TooShort);
    }
    out[0] = 0x7E;
    out[1] = nf_second;
    out[2] = merge_type_len(kind, l_u8);
    out[3..5].copy_from_slice(&serial_mfg.to_le_bytes());
    out[5..7].copy_from_slice(&serial_dev.to_le_bytes());
    out[7] = 0x00;
    out[8..8 + variable.len()].copy_from_slice(variable);
    let c = crc8(&out[2..8 + variable.len()]);
    out[8 + variable.len()] = c;
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_ex_data_example_roundtrip() {
        let raw = [
            0x7Eu8, 0x9F, 0x4C, 0xA1, 0xA8, 0x5D, 0x55, 0x00, 0x11, 0xE8, 0x23, 0x21, 0x1B, 0x00,
            0xF4,
        ];
        let p = decode_ex_packet(&raw).expect("decode");
        assert_eq!(p.type_len, 0x4C);
        assert_eq!(p.header.kind, ExPacketKind::Data);
        assert_eq!(p.header.serial_mfg, 0xA8A1);
        assert_eq!(p.header.serial_dev, 0x555D);
        let (_, dec, m) = unpack_int14(u16::from_le_bytes([0xE8, 0x23]));
        assert_eq!(dec, 1);
        assert_eq!(m, 1000);
        let (_, dec2, m2) = unpack_int14(u16::from_le_bytes([0x1B, 0x00]));
        assert_eq!(dec2, 0);
        assert_eq!(m2, 27);
    }

    #[test]
    fn encode_matches_pdf_data() {
        let f1 = DataField {
            id: 1,
            dtype: DataType::Int14,
            raw: [0xE8, 0x23, 0, 0, 0],
            raw_len: 2,
        };
        let f2 = DataField {
            id: 2,
            dtype: DataType::Int14,
            raw: [0x1B, 0x00, 0, 0, 0],
            raw_len: 2,
        };
        let mut out = [0u8; 32];
        let n = encode_ex_data_packet(
            0x9F,
            0xA8A1,
            0x555D,
            &[f1, f2],
            &mut out,
        )
        .unwrap();
        assert_eq!(&out[..n], &[
            0x7E, 0x9F, 0x4C, 0xA1, 0xA8, 0x5D, 0x55, 0x00, 0x11, 0xE8, 0x23, 0x21, 0x1B, 0x00,
            0xF4,
        ]);
    }

    #[test]
    fn pdf_ex_text_decode() {
        let raw = [
            0x7E, 0x9F, 0x0F, 0xA1, 0xA8, 0x5D, 0x55, 0x00, 0x02, 0x2A, 0x54, 0x65, 0x6D, 0x70,
            0x2E, 0xB0, 0x43, 0x28,
        ];
        let p = decode_ex_packet(&raw).unwrap();
        assert_eq!(p.header.kind, ExPacketKind::Text);
        let body = &p.post_type[EX_PREFIX_LEN..p.post_type.len() - 1];
        assert_eq!(body[0], 0x02);
        assert_eq!(body[1], 0x2A);
        assert_eq!(&body[2..7], b"Temp.");
        assert_eq!(&body[7..9], &[0xB0, 0x43]);
    }

    #[test]
    fn data_field_iter_pdf() {
        let raw = [
            0x7Eu8, 0x9F, 0x4C, 0xA1, 0xA8, 0x5D, 0x55, 0x00, 0x11, 0xE8, 0x23, 0x21, 0x1B, 0x00,
            0xF4,
        ];
        let p = decode_ex_packet(&raw).unwrap();
        let var = ex_variable_slice(p.post_type).unwrap();
        let mut it = ExDataFieldIter::new(var);
        let f1 = it.next().unwrap().unwrap();
        assert_eq!(f1.id, 1);
        assert_eq!(f1.dtype, DataType::Int14);
        let f2 = it.next().unwrap().unwrap();
        assert_eq!(f2.id, 2);
        assert_eq!(f2.dtype, DataType::Int14);
        assert!(it.next().is_none());
    }
}
