# b32-codec

`b32-codec` is a small command line utility for RFC 4648 base32. It reads
binary input, emits the canonical upper-case alphabet, and turns that text back
into bytes. Only the Rust standard library is used.

## Quick start

    cargo run --quiet -- encode samples/hello.bin
    MZXW6YTBOI======

Passing `-` as the file reads standard input, and `--no-padding` drops the
trailing `=` characters:

    printf 'foo' | cargo run --quiet -- encode -
    MZXW6===
    printf 'foo' | cargo run --quiet -- encode --no-padding -
    MZXW6

## How it works

The encoder walks the input byte by byte, accumulating eight bits at a time in
a 32-bit buffer. Every five accumulated bits select one symbol from the
alphabet `A-Z2-7`, the canonical ordering from section 6 of the RFC. Bits left
over after the final symbol are shifted into place and zero-filled before the
`=` characters are appended.

The decoder repeats the walk in reverse. It stops at the first `=`, checks that
every remaining character is also `=`, and rebuilds bytes from five-bit groups.
Two conditions are treated as errors:

* a symbol outside the alphabet, reported with its byte position;
* leftover bits that are not zero, which usually means truncated input.

## Options

| Flag | Effect |
| --- | --- |
| `--no-padding` | omit `=` when encoding, accept unpadded input when decoding |
| `--out <path>` | write the result to a file instead of standard output |
| `-h`, `--help` | print usage and exit with status zero |

Exit codes are `0` for success, `1` for I/O or codec failures, and `2` for
argument errors. The positional argument names the input file; `-` or an
omitted path means standard input.

## Project layout

    src/main.rs    argument parsing, I/O, exit codes
    src/codec.rs   encoder, decoder, unit tests
    src/error.rs   B32Error enum and its Display impl

## Development and tests

    cargo test
    cargo fmt --check
    cargo clippy --all-targets

The unit tests in `src/codec.rs` cover the RFC vectors for `f` through
`foobar`, padding-free round trips, invalid symbols, and the non-zero trailing
bit case.

## Limitations

The alphabet is fixed: no base32hex, no Crockford variant. Input is read into
memory in full, so very large files are out of scope.

## License

MIT. See `LICENSE`.
