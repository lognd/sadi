# SADI v2.7 firmware

Firmware for the Out-of-the-Box Electronics SADI v2.7 data-acquisition board
(ATxmega64A3U behind an FTDI FIFO), plus tutorials on flashing, connecting and
using it.

- [firmware/](firmware/README.md): the firmware, its status and rebuild spec.
- [docs/tutorials/](docs/tutorials/README.md): step-by-step tutorials.
- [docs/protocol.md](docs/protocol.md): the wire protocol reference.
- `crates/sadi-proto`: a Rust host library and the `hwprobe` tool, kept as a
  pilot and worked example for the tutorials (not a product of this repo).
- `packaging/udev/99-sadi.rules`: Linux device permissions.

Project status: the original v2.7 source was lost with its machine. See
[firmware/README.md](firmware/README.md) for how it is being recovered.
