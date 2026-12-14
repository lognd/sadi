# SADI v2.7 firmware and tutorials

The SADI is a USB data-acquisition board from Out of the Box Electronics
(ATxmega64A3U behind an FTDI bridge). This repository holds what is needed to
flash it, talk to it and replace its firmware:

- [docs/tutorials/](docs/tutorials/README.md): flashing, connecting and using
  the board, step by step.
- [firmware/](firmware/README.md): a from-scratch Rust firmware core for the
  v1.003 MOM protocol, with its hardware map and build notes.
- [docs/protocol.md](docs/protocol.md): the wire protocol, with
  [test vectors](docs/protocol-vectors.json).
- [docs/hardware-verification.md](docs/hardware-verification.md): everything
  that still has to be checked on a physical board.
- [docs/sources.md](docs/sources.md): the vendor files the facts come from.
- `crates/sadi-proto`: a Rust host library and the `hwprobe` bench tool.
- `packaging/udev/99-sadi.rules`: Linux device permissions.

## Status

- The vendor v1.003 image can be flashed over USB
  ([tutorial 3](docs/tutorials/03-flash.md)).
- The replacement core passes host tests but has no board layer and no image,
  and has never run on hardware.
- The protocol comes from static analysis; no board has confirmed it.

## Check it

    cargo test -p sadi-fw
    cargo test -p sadi-proto
