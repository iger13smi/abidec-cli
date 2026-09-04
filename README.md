# abidec-cli

Decode fixed-width Ethereum ABI return data without pulling in a runtime ABI library.

```sh
cargo run -- uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000001111111111111111111111111111111111111111
```

Sample output:

```text
uint256=0x000000000000000000000000000000000000000000000000000000000000002a
address=0x1111111111111111111111111111111111111111
```

## What this is

This is a small learning project for reading static ABI words. It supports four fixed-width types: `uint256`, `address`, `bool`, and `bytes32`. Each value must occupy one 32-byte word. The CLI takes a comma-separated type list and one hex payload.

## How it works

1. Parse the type names from the first argument.
2. Strip `0x` from the payload and convert it to bytes.
3. Check that the payload length is exactly `types.len() * 32`.
4. Decode each word and print one `type=value` line.

The decoder checks address padding and bool values. A dirty address word or a bool outside `0` and `1` is rejected.

## Options and exit codes

The CLI accepts exactly two positional arguments.

| Argument | Required | Meaning |
| --- | --- | --- |
| `types` | yes | Comma-separated list, for example `uint256,bool` |
| `data` | yes | `0x`-prefixed ABI return payload |

Exit code `0` means every word decoded. Exit code `2` means the arguments or data were rejected. Error messages go to stderr.

## Supported types

| Type | Output shape | Notes |
| --- | --- | --- |
| `uint256` | `uint256=0x...` | Full 32-byte word, hex encoded |
| `address` | `address=0x...` | Upper 12 bytes must be zero |
| `bool` | `bool=true` or `bool=false` | Last byte must be `0` or `1` |
| `bytes32` | `bytes32=0x...` | Full 32-byte word, hex encoded |

## Development and tests

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

The unit tests live beside the decoder in `src/decode.rs` and in `src/main.rs`. They cover happy paths, padding checks, length errors, hex parsing, and CLI argument checks.

## Project layout

```text
src/main.rs    command line entry point and CLI tests
src/decode.rs  ABI types, hex parsing, decoding, and unit tests
Cargo.toml     package metadata with no dependencies
```

## Limitations

This tool only handles static values with no offsets, arrays, tuples, or dynamic bytes. It is meant for quick inspection and small scripts, not as a full ABI codec. The code uses only the Rust standard library.

## License

MIT. See `LICENSE`.
