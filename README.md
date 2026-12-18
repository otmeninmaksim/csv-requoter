# csv-requoter

A small Rust CLI for normalising CSV quoting. It reads a file, parses RFC 4180 fields, and writes a canonical copy with quoting only where the data needs it.

## What it does
- Parses quoted fields, escaped double quotes, embedded commas, and embedded CR/LF newlines.
- Re-quotes fields that contain commas, quotes, CR, or LF.
- Uses CRLF between records in the output.
- Accepts LF or CRLF input and leaves a trailing newline out of the rewritten file.
- Rejects unclosed quotes, quotes inside unquoted fields, and text after a closing quote.

## Usage
```sh
cargo run -- rows.csv --out fixed.csv
```

The command requires an input path and an `--out` path. `-h` and `--help` print the usage line.

Input:
```csv
id,note
1,"hello, world"
2,"say ""hi"""
```

Output:
```csv
id,note
1,"hello, world"
2,"say ""hi"""
```
with CRLF line endings.

## Limits
- The parser works on UTF-8 text and does not infer column types.
- It does not stream very large files; the whole input is held in memory.
- Output is always RFC 4180-style CRLF, even when the input used LF.

## Tests
```sh
cargo test
```
`cargo check --all-targets` should also pass with no dependencies beyond the standard library.
