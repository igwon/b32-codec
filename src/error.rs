//! Error type shared by the encoder and the decoder.

use std::fmt;

/// Failure modes reported by the base32 codec.
///
/// Each variant carries enough context to point at the offending input
/// position, so the command line front end can print a useful message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum B32Error {
    /// A character outside the RFC 4648 alphabet was encountered.
    InvalidSymbol { position: usize, symbol: char },
    /// Padding appeared before the final quantum.
    InvalidPadding { position: usize },
    /// Padding was required but the input length is not a multiple of eight.
    MissingPadding { length: usize },
    /// Leftover bits after the final symbol were not zero.
    NonZeroTrailingBits { bits: u32 },
}

impl fmt::Display for B32Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            B32Error::InvalidSymbol { position, symbol } => {
                write!(f, "invalid base32 symbol {:?} at position {}", symbol, position)
            }
            B32Error::InvalidPadding { position } => {
                write!(f, "padding character at invalid position {}", position)
            }
            B32Error::MissingPadding { length } => {
                write!(f, "input length {} is not a multiple of eight", length)
            }
            B32Error::NonZeroTrailingBits { bits } => {
                write!(f, "{} trailing bits left set after the final symbol", bits)
            }
        }
    }
}

impl std::error::Error for B32Error {}
