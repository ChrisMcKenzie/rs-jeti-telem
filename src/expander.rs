//! Expander navigation: `0x7E`, `0xNL` (L=1), `0x31` to return to Expander menu.

/// Encode escape packet (3 bytes). `nf_second` e.g. `0x31` with appropriate high nibble per bus.
pub fn encode_expander_escape(nf_second: u8, out: &mut [u8]) -> Option<usize> {
    if out.len() < 3 {
        return None;
    }
    out[0] = 0x7E;
    out[1] = nf_second;
    out[2] = 0x31;
    Some(3)
}

pub fn decode_expander_escape(frame: &[u8]) -> Option<()> {
    if frame.len() < 3 || frame[0] != 0x7E || frame[2] != 0x31 {
        return None;
    }
    Some(())
}
