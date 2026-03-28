//! CRC-8 from JETI spec: polynomial x⁸ + x² + x + 1, init 0, computed from the third
//! byte of an EX message (first byte after `0x7E` and `0xNF`) through the last payload byte.

const POLY: u8 = 0x07;

/// One byte step of the CRC (matches reference C in the protocol PDF).
#[inline]
pub fn update_crc(data_byte: u8, acc: u8) -> u8 {
    let mut crc_u = data_byte ^ acc;
    for _ in 0..8 {
        crc_u = if crc_u & 0x80 != 0 {
            POLY ^ crc_u.wrapping_shl(1)
        } else {
            crc_u.wrapping_shl(1)
        };
    }
    crc_u
}

/// CRC over a slice (accumulator starts at 0).
#[inline]
pub fn crc8(data: &[u8]) -> u8 {
    let mut acc = 0u8;
    for &b in data {
        acc = update_crc(b, acc);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex_data_example_from_pdf() {
        let payload = [
            0x4C, 0xA1, 0xA8, 0x5D, 0x55, 0x00, 0x11, 0xE8, 0x23, 0x21, 0x1B, 0x00,
        ];
        assert_eq!(crc8(&payload), 0xF4);
    }
}
