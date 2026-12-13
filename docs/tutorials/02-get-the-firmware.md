# 2. Get the firmware

The firmware is rebuilt from the protocol docs; there is no vendor image in the
repo. The portable core lives in `crates/sadi-fw` and is documented in
[firmware/README.md](../../firmware/README.md).

Check the core on your computer (no board needed):

```sh
cargo test -p sadi-fw
```

The tests compare every byte the firmware emits with
`docs/protocol-vectors.json`. An image for the board does not exist yet: it
needs an XMEGA hardware layer and a cross build, see
[firmware/build.md](../../firmware/build.md).
