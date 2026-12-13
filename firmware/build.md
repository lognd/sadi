# Build and test

Host tests (no hardware), from the repo root:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test -p sadi-fw
    cargo test -p sadi-proto

`sadi-fw` is `no_std`, so it can be linked into an AVR image once a HAL exists.
The AVR cross-build (toolchain, target, linker script), the XMEGA `Hal`, and
flashing with `avrdude -c atmelice_pdi -p x64a3u` need the board and the user.
Nothing in this repo builds or flashes an image yet.
