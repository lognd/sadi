<p align="center">
  <img src="docs/assets/sadi-banner.svg" alt="sadi: firmware, wire protocol and tutorials for a USB data-acquisition board." width="100%"/>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="https://github.com/lognd/sadi/actions/workflows/ci.yml"><img src="https://github.com/lognd/sadi/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <img src="https://img.shields.io/badge/hardware-unverified-orange.svg" alt="Hardware: unverified">
</p>

# SADI

**Everything needed to flash, talk to and re-implement the SADI, a USB
data-acquisition board from Out of the Box Electronics: tutorials, a
documented wire protocol with test vectors, a Rust host library and a
from-scratch Rust firmware core.**

The board is an ATxmega64A3U behind an FTDI bridge, with four analog inputs,
two analog outputs, digital pins and quadrature encoders
([tutorial 1](docs/tutorials/01-what-is-sadi.md)).

Status: **pre-hardware.** The protocol comes from static analysis, the host
code is tested against a simulator, and nothing here has been run on a
physical board. This project is not affiliated with or endorsed by the vendor.

---

## Why

The board works with the vendor's LabVIEW library. Doing anything else with it
runs into gaps:

- **No firmware source.** The vendor ships `.hex` images, so the board's
  behaviour can be read only from the machine code.
- **No protocol document.** What travels over USB is defined by the firmware
  and a Windows DLL.
- **Quirks look like physics.** The v1.003 DLL decodes a bottomed-out bipolar
  input as positive full scale, and reads the upper half of a unipolar range
  as negative ([protocol.md](docs/protocol.md) section 4).
- **Setup knowledge is scattered** across batch files, readmes and course
  handouts.

This repository writes those facts down once, says where each came from, and
keeps a list of the ones a board still has to confirm.

## How it works

1. **Read.** The vendor images and DLL are disassembled. Each protocol
   statement is tagged with its evidence: firmware, DLL, both or inferred.
2. **Pin.** Example packets become
   [protocol-vectors.json](docs/protocol-vectors.json), bytes in and values
   out.
3. **Implement twice.** `sadi-proto` (host) and `sadi-fw` (board) are written
   from the document and tested against the same vectors and against each
   other.
4. **Verify.** Each assumption has a row in the
   [hardware checklist](docs/hardware-verification.md), with the capture that
   would settle it.

```text
  computer                                              SADI board
  sadi-proto  <--USB-->  FTDI bridge  <--8-bit FIFO-->  ATxmega64A3U
  momLab.dll                                            vendor image, or sadi-fw (no image yet)
```

## A short tour

A command is 62 bytes, a reply is 612. There is no baud rate and no checksum.
Asking a v1.003 board for its version looks like this:

```text
host    55 04  00 x 56  AA 55 AA 55
board   55 04 01 00  00 00 00 00  00 01 00 03  00 x 596  AA 55 AA 55
              |                   |
              state: booted       firmware 1.003
```

The same exchange runs against the built-in simulator, with no board:

```sh
cargo run -p sadi-proto --example hwprobe -- query --sim clean
```

```text
query ok report=hwprobe-out/board-query.json rx=hwprobe-out/board-query.bin
```

The report holds the firmware version, device state and round-trip time of each
query; the `.bin` files hold every byte sent and received, ready to replay.

## What it can do

**Tutorials.** [Seven short steps](docs/tutorials/README.md) from unboxing to
packets: the images, flashing over USB with `avrdude`, drivers, the protocol,
captures and troubleshooting.

**Protocol reference.**
- v1.003 (MOM) framing, commands, state machine and ADC scaling, with
  firmware and DLL addresses.
- The v3.41 protocol (CRC-framed) from its image and DLL.

**Host library, `sadi-proto`.**
- Codec with resynchronising decoder, and a typed session (connect, stream,
  stop).
- Serial transport, capture and replay.
- Simulator with signal and byte-level fault injection.
- `hwprobe`, a scripted bench tool that keeps every byte.

**Firmware core, `sadi-fw`.**
- `no_std`, no `unsafe`, one `Hal` trait as the hardware boundary.
- Command parser, packet builders, device state machine and ADS8688 words.

## What works today

| Part | State |
|---|---|
| Flashing the vendor v1.003 image over USB | Vendor procedure written up; not run by this project |
| `sadi-proto` against the simulator | Tested in CI |
| `sadi-proto` against a board | Never run |
| `sadi-fw` logic | Host tests only |
| `sadi-fw` board image | Does not exist: no XMEGA `Hal`, no AVR build |
| Pendulum image (`SADI_Pendulum_CC_v1.115.hex`) | Not analysed |

## What it is not

Not a replacement for the vendor's LabVIEW library, not a lab application, and
not a place to download vendor files: none of the vendor's binaries are kept
here. [sources.md](docs/sources.md) lists them with their hashes and, where one
exists, the vendor's download link.

## Quickstart

With a board, follow the [tutorials](docs/tutorials/README.md). Without one,
you need a stable Rust toolchain:

```sh
git clone https://github.com/lognd/sadi
cd sadi
cargo test --workspace
cargo run -p sadi-proto --example hwprobe -- query --sim clean
```

## Documentation

| Document | Contents |
|---|---|
| [Documentation map](docs/README.md) | Every document and its status |
| [Tutorials](docs/tutorials/README.md) | Flash, connect and use the board |
| [Protocol](docs/protocol.md) | The wire protocol and its evidence |
| [Test vectors](docs/protocol-vectors.json) | Packets and expected values |
| [Host crate](docs/sadi-proto.md) | `sadi-proto` modules and tools |
| [Firmware](firmware/README.md) | What the core does and what is missing |
| [Hardware map](firmware/hardware-map.md) | Pins and peripherals a board layer must drive |
| [Hardware checklist](docs/hardware-verification.md) | What still needs a board |
| [Sources](docs/sources.md) | Vendor files and hashes |

## Project layout

| Path | Contents |
|---|---|
| `crates/sadi-proto/` | Host library, simulator and `hwprobe` |
| `crates/sadi-fw/` | Firmware core |
| `firmware/` | Firmware notes, build notes and hardware map |
| `docs/` | Protocol, tutorials and checklist |
| `packaging/udev/` | Linux device rules |
| `changelog.d/` | Changelog fragments |

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md). The most useful contribution is a
capture from a real board. MIT licensed; see [LICENSE](LICENSE). The license
covers this repository's own work, not the vendor's software.
