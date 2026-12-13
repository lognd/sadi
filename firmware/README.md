# Firmware

Status: source not yet in the repo.

The original SADI v2.7 firmware source was on a computer that no longer
exists. Two recovery routes, in order:

1. Ask Out-of-the-Box Electronics for the source or the released image. Place
   it under `firmware/src/` (source) or `firmware/images/` (binary, with its
   checksum recorded here).
2. Rebuild from the current work: the behaviour is specified by
   [../docs/protocol.md](../docs/protocol.md) (commands, packet layout, state
   machine, ADC ranges, FIFO timing) and checked by
   [../docs/protocol-vectors.json](../docs/protocol-vectors.json), the
   `sadi-proto` simulator and codec tests. A rebuild is accepted when
   `hwprobe` against the board matches the checklist in
   [../docs/hardware-verification.md](../docs/hardware-verification.md).

Target: ATxmega64A3U, 32 MHz internal RC with DFLL, 8-bit parallel FIFO to the
FTDI bridge (protocol.md section 1).

Layout once source lands:

- `firmware/src/` source, `firmware/build.md` toolchain and exact commands,
  `firmware/images/` released images with SHA-256.
