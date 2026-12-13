# Firmware

Status: rebuilt from scratch from the protocol docs (the v2.7 source is
unavailable and the recovery route was dropped; see ticket 01M9PZCGZK0E3HPD4BQTSE81V1).
Scope: the v1.003 MOM protocol only. The v3.41 firmware is not rebuilt.

Target: ATxmega64A3U, 32 MHz internal RC with DFLL, 8-bit parallel FIFO to the
FTDI bridge ([../docs/protocol.md](../docs/protocol.md) section 1).

## What exists

- `crates/sadi-fw`: the portable firmware core, `no_std`, no `unsafe`.
  - `rx` command parser (62-byte frames, tail check, rescan on mismatch).
  - `tx` packet builders and the 50-sample data stream.
  - `device` state machine (Booted, Stopped, Running) over a `Hal` trait.
  - `ads8688` command words and register frames.
- The `Hal` trait is the only hardware boundary. Tests drive the core with a
  recording fake board and check the output byte for byte against
  [../docs/protocol-vectors.json](../docs/protocol-vectors.json), and against the
  `sadi-proto` reference decoder.

## What does not exist yet

- An XMEGA register-level `Hal` implementation and an AVR image build. Both
  need the board and the user; see [hardware-map.md](hardware-map.md) for the
  pin and peripheral map the HAL must implement and [build.md](build.md) for
  the commands.
- No `firmware/images/` exist. Nothing here has run on hardware.

## Decisions to verify on hardware

Recorded as rows in [../docs/hardware-verification.md](../docs/hardware-verification.md):

- The data-stream phase and msgCount reset on Start and Stop.
- A Query received mid data packet is answered at the next packet boundary.
- msgCount is 0 on the first packet after Start.
- The ADS8688 register write frame is `(addr << 9) | 0x100 | value`, from the
  datasheet.
- Range codes are passed to the ADC verbatim, valid or not.
