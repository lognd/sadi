# Build and test

Status: current

Host tests, from the repository root (stable toolchain, set in
`rust-toolchain.toml`, no board needed):

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test -p sadi-fw
    cargo test -p sadi-proto

## Board image

Not available. Producing one needs:

1. An XMEGA implementation of the `Hal` trait ([hardware-map.md](hardware-map.md)).
2. An AVR target, linker script and reset vector for the ATxmega64A3U.
3. An Intel HEX file, flashed the same way as the vendor images
   ([tutorial 3](../docs/tutorials/03-flash.md)).

Steps 1 and 2 need a board to test against. Keep the vendor MOM image at hand so
the board can be restored.
