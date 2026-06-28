# jmin-rs

A small Rust minifier for JSON that keeps object key order intact. Instead
of parsing into a value tree it tokenizes the source and copies each token
slice into the output, so numbers keep their spelling and strings keep
their escapes.

## Behaviour

- Key order is preserved because no map is ever built.
- Numbers keep their original text: `1.50` stays `1.50`, `1e3` stays `1e3`.
- String escapes are validated but copied verbatim, `\u` pairs included.
- Duplicate keys pass through untouched; nothing is deduplicated.
- Container balance is checked before any bytes are written.
- Parse errors leave the target file untouched.

## Usage

```
cargo build --release
./target/release/jmin data/abi.json --out data/abi.min.json
./target/release/jmin data/abi.json --stats
```

Without `--out` the minified document goes to stdout. `--stats` prints a
byte and token summary to stderr, which keeps piped output clean.

## Exit codes

- `0` minified successfully
- `1` input or output could not be read or written
- `2` command line was not understood
- `3` input was not valid JSON syntax

## Caveats

- The scanner checks syntax, not schema: a trailing comma is rejected,
  a missing required field is not.
- The whole file is read into memory; this is not a streaming filter.
- Unicode escapes are not normalised, so `\u00e9` and `é` stay distinct.

## Tests

```
cargo test
```

The suite covers whitespace removal, key ordering, number spelling,
literal passthrough, and the error paths for unterminated strings and
unbalanced containers.
