# Firmware

Status: current

`crates/sadi-fw` is a from-scratch implementation of the v1.003 MOM protocol,
written from [../docs/protocol.md](../docs/protocol.md) because the v2.7 source
is not available (ticket 01M9PZCGZK0E3HPD4BQTSE81V1). The v3.41 protocol and the
pendulum image's behaviour are not implemented.

Target: ATxmega64A3U at 32 MHz with an 8-bit parallel FIFO to the FTDI bridge
(protocol.md section 1).

## What exists

- `rx`: parser for the 62-byte command frame, with tail check and rescan.
- `tx`: packet builders and the 50-sample data stream.
- `device`: state machine (booted, stopped, running) over a `Hal` trait.
- `ads8688`: ADC command words and register frames.

The core is `no_std` with no `unsafe`. The `Hal` trait is its only hardware
boundary. Tests drive it with a recording fake board and compare the output
byte for byte with [../docs/protocol-vectors.json](../docs/protocol-vectors.json)
and with the `sadi-proto` decoder.

## What does not exist

- An XMEGA register-level `Hal` implementation ([hardware-map.md](hardware-map.md)
  lists what it must drive).
- An AVR cross-build and image ([build.md](build.md)). To run a board today,
  flash the vendor image ([tutorial 3](../docs/tutorials/03-flash.md)).

## Choices to confirm on hardware

Each has a row in
[../docs/hardware-verification.md](../docs/hardware-verification.md):

- Start and Stop restart the data-stream phase, and msgCount is 0 on the first
  packet after Start (row 17). The vendor image does not reset its phase
  (protocol.md section 3.4); this is a deliberate difference.
- A Query received during a data packet is answered at the next packet boundary
  (row 18).
- The ADS8688 register write frame is `(addr << 9) | 0x100 | value`, from the
  datasheet; range codes are passed through unchecked (row 19).
