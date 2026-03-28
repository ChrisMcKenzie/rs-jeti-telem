//! Alarm extension: `0x7E`, length nibble pair, `0x22` / `0x23`, Morse letter `A`..=`Z`.

/// After `0x7E`: second byte `0xNL` with L = number of following bytes (always 2 in spec).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlarmPacket {
    pub with_reminder_tone: bool,
    pub letter: u8,
}

impl AlarmPacket {
    pub fn morse_ascii(self) -> Option<char> {
        let c = self.letter;
        if c.is_ascii_uppercase() {
            Some(c as char)
        } else {
            None
        }
    }
}

/// Bit flags for Jetibox button byte (slave → master within 20 ms window).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlarmFlags {
    pub left_pressed: bool,
    pub down_pressed: bool,
    pub up_pressed: bool,
    pub right_pressed: bool,
}

impl AlarmFlags {
    pub fn from_jetibox_byte(b: u8) -> Self {
        Self {
            left_pressed: b & 0x80 == 0,
            down_pressed: b & 0x40 == 0,
            up_pressed: b & 0x20 == 0,
            right_pressed: b & 0x10 == 0,
        }
    }

    pub fn to_jetibox_byte(self) -> u8 {
        let mut v = 0xF0u8;
        if !self.left_pressed {
            v |= 0x80;
        }
        if !self.down_pressed {
            v |= 0x40;
        }
        if !self.up_pressed {
            v |= 0x20;
        }
        if !self.right_pressed {
            v |= 0x10;
        }
        v
    }
}

/// Encode alarm into `out` (4 bytes). `nf_second` is the second protocol byte (`0xN2` style; use e.g. `0x92` in PDF example).
/// Returns number of bytes written (4).
pub fn encode_alarm_packet(packet: AlarmPacket, nf_second: u8, out: &mut [u8]) -> Option<usize> {
    if out.len() < 4 {
        return None;
    }
    out[0] = 0x7E;
    out[1] = nf_second;
    out[2] = if packet.with_reminder_tone {
        0x23
    } else {
        0x22
    };
    out[3] = packet.letter;
    Some(4)
}

/// Decode fixed 4-byte alarm frame after finding `0x7E`.
pub fn decode_alarm_packet(frame: &[u8]) -> Option<AlarmPacket> {
    if frame.len() < 4 || frame[0] != 0x7E {
        return None;
    }
    let mode = frame[2];
    let with_reminder = match mode {
        0x22 => false,
        0x23 => true,
        _ => return None,
    };
    Some(AlarmPacket {
        with_reminder_tone: with_reminder,
        letter: frame[3],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_alarm_example() {
        let raw = [0x7E, 0x92, 0x23, 0x59];
        let a = decode_alarm_packet(&raw).unwrap();
        assert!(a.with_reminder_tone);
        assert_eq!(a.letter, b'Y');
    }
}
