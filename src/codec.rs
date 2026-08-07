//! RFC 4648 base32 transform with optional padding.

use crate::error::B32Error;

/// Canonical alphabet from RFC 4648 section 6.
const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Map one input byte to its five-bit value, accepting lower case as well.
fn symbol_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a'),
        b'2'..=b'7' => Some(byte - b'2' + 26),
        _ => None,
    }
}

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

/// Decode a base32 string into raw bytes.
///
/// Trailing `=` characters are accepted and ignored. When `require_padding` is
/// set, the input length must be a multiple of eight.
pub fn decode(input: &str, require_padding: bool) -> Result<Vec<u8>, B32Error> {
    let text = input.trim();
    let bytes = text.as_bytes();
    let mut body_len = bytes.len();
    while body_len > 0 && bytes[body_len - 1] == b'=' {
        body_len -= 1;
    }
    if require_padding && bytes.len() % 8 != 0 {
        return Err(B32Error::MissingPadding { length: bytes.len() });
    }
    if bytes.len() - body_len > 6 {
        return Err(B32Error::InvalidPadding { position: body_len });
    }
    let mut out = Vec::with_capacity(body_len * 5 / 8);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for (position, &byte) in bytes[..body_len].iter().enumerate() {
        let value = symbol_value(byte).ok_or(B32Error::InvalidSymbol {
            position,
            symbol: byte as char,
        })?;
        buffer = (buffer << 5) | u32::from(value);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }
    if bits > 0 && (buffer & ((1 << bits) - 1)) != 0 {
        return Err(B32Error::NonZeroTrailingBits { bits });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_rfc_vectors() {
        assert_eq!(encode(b"", true), "");
        assert_eq!(encode(b"f", true), "MY======");
        assert_eq!(encode(b"fo", true), "MZXQ====");
        assert_eq!(encode(b"foo", true), "MZXW6===");
        assert_eq!(encode(b"foob", true), "MZXW6YQ=");
        assert_eq!(encode(b"fooba", true), "MZXW6YTB");
        assert_eq!(encode(b"foobar", true), "MZXW6YTBOI======");
    }

    #[test]
    fn omits_padding_on_request() {
        assert_eq!(encode(b"foo", false), "MZXW6");
        assert_eq!(encode(b"foobar", false), "MZXW6YTBOI");
    }

    #[test]
    fn decodes_padded_and_unpadded() {
        assert_eq!(decode("MZXW6===", true).unwrap(), b"foo");
        assert_eq!(decode("MZXW6", false).unwrap(), b"foo");
        assert_eq!(decode("MZXW6YTBOI======", false).unwrap(), b"foobar");
    }

    #[test]
    fn round_trips_binary_payloads() {
        let payload: Vec<u8> = (0u8..=255).collect();
        let text = encode(&payload, true);
        assert_eq!(text.len() % 8, 0);
        assert_eq!(decode(&text, true).unwrap(), payload);
    }

    #[test]
    fn rejects_symbols_outside_alphabet() {
        let error = decode("MZ1W6", false).unwrap_err();
        assert_eq!(error, B32Error::InvalidSymbol { position: 2, symbol: '1' });
    }

    #[test]
    fn rejects_missing_padding_when_required() {
        let error = decode("MZXW6", true).unwrap_err();
        assert_eq!(error, B32Error::MissingPadding { length: 5 });
    }

    #[test]
    fn rejects_non_zero_trailing_bits() {
        let error = decode("MZ", false).unwrap_err();
        assert_eq!(error, B32Error::NonZeroTrailingBits { bits: 2 });
    }
}
