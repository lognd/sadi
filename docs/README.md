# SADI documentation

Status: current

The map of every document. Every change updates the doc it owns in the same
commit.

## Start here

| Document | For |
|---|---|
| [tutorials/](tutorials/README.md) | Flashing, connecting and using the board |
| [../firmware/README.md](../firmware/README.md) | The replacement firmware core |
| [../firmware/build.md](../firmware/build.md) | Building and testing |
| [../firmware/hardware-map.md](../firmware/hardware-map.md) | Pins and peripherals |

## Reference

| Document | Contents |
|---|---|
| [protocol.md](protocol.md) | Wire protocol, v1.003 and v3.41 |
| [protocol-vectors.json](protocol-vectors.json) | Test vectors |
| [LIB 3.0 reference](https://www.ootbelec.com/s/LIB-30-Reference.pdf) | Vendor library reference (external) |
| [SADI 2 specifications](https://www.ootbelec.com/s/SADI-2-Specifications.pdf) | Vendor specification (external) |
| [sources.md](sources.md) | Vendor files, hashes and gaps |

## Host crate

| Document | Contents |
|---|---|
| [sadi-proto.md](sadi-proto.md) | Overview |
| [device/codec.md](device/codec.md) | Commands, packets, scaling, decoder |
| [device/session.md](device/session.md) | Typed session |
| [device/serial.md](device/serial.md) | Serial transport |
| [device/hwprobe.md](device/hwprobe.md) | Bench probe, capture and replay |
| [device/simulator.md](device/simulator.md) | Simulated device |
| [device/sim-faults.md](device/sim-faults.md) | Signal faults and scenarios |
| [device/sim-byte-faults.md](device/sim-byte-faults.md) | Byte-level faults |
| [device/v3.md](device/v3.md) | Optional v3.41 codec |

## Bench

| Document | Contents |
|---|---|
| [hardware-verification.md](hardware-verification.md) | What still needs a board |
| [hardware/captures/README.md](hardware/captures/README.md) | Where captures go |
