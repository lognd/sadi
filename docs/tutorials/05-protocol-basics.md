# 5. Talk to it: packets and commands

Status: current

This is the v1.003 (MOM) protocol; [protocol.md](../protocol.md) sections 1 to 6
give the sources. Example bytes are in
[protocol-vectors.json](../protocol-vectors.json). There is no baud rate and no
checksum.

## Commands: 62 bytes to the board

`55`, opcode, 56 payload bytes, then `AA 55 AA 55`.

| Opcode | Command | Payload |
|---|---|---|
| 01 | Start | range code for ADC channels 0 to 3, rest zero |
| 02 | Stop | zero |
| 03 | Reset | zero |
| 04 | Query | zero |

## Replies: 612 bytes from the board

| Offset | Content |
|---|---|
| 0 | `55` |
| 1 | type: 4 version, 5 data, 2 Stop acknowledge |
| 2 | state: 1 booted, 2 stopped, 3 running |
| 3 | digital inputs (data packets) |
| 4-7 | packet counter, little-endian |
| 8-607 | 50 samples of 12 bytes: encoder (int32 little-endian), then ADC 0 to 3 (uint16 big-endian) |
| 608-611 | `AA 55 AA 55` |

A normal run: Query, Reset, Query, Start, read packets, Stop. Start has no
separate reply; the first data packet carries state 3.

## Raw counts to volts

With `FS` the full scale of the range code (1 is 5.12 V, the default; the table
is in protocol.md section 4), for a bipolar range:

```
volts = (raw - 32768) / 32768 * FS
```

This is the ideal conversion. The vendor DLL computes a slightly different value
and gets unipolar ranges wrong; protocol.md section 4 documents both, and which
one matches the board is unverified.

## From Rust

Build a `Session` over the simulator, a serial port or a replay, then connect,
query, start, read blocks and stop. See
[device/session.md](../device/session.md) and
[device/codec.md](../device/codec.md).
