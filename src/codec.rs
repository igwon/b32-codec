//! RFC 4648 base32 transform with optional padding.

/// Canonical alphabet from RFC 4648 section 6.
const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Encode `input` as upper-case base32.
///
/// With `padding` set, `=` characters are appended until the output length is
/// a multiple of eight, which is the canonical RFC 4648 form.
pub fn encode(input: &[u8], padding: bool) -> String {
    let mut out = String::with_capacity((input.len() * 8 + 4) / 5);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in input {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let index = ((buffer >> bits) & 0x1f) as usize;
            out.push(ALPHABET[index] as char);
        }
    }
    if bits > 0 {
        let index = ((buffer << (5 - bits)) & 0x1f) as usize;
        out.push(ALPHABET[index] as char);
    }
    if padding {
        while out.len() % 8 != 0 {
            out.push('=');
        }
    }
    out
}
