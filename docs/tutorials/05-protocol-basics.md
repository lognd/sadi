# 5. Talk to it: packets and commands

Status: current

A v1.003 command is 62 bytes: sync `0x55`, opcode, 56-byte payload, tail
`AA 55 AA 55`; there is no CRC. The v3.41 protocol instead uses
`55 <opcode> <payload> <crc16>`. The device sends fixed-size packets
(ack, version, data). Raw ADC counts become volts via the range table in
[protocol.md](../protocol.md) section 4.

Try it from Rust with the `sadi-proto` pilot crate: build a `Session` on a
transport (simulator, serial or replay), call connect, query, start, read
blocks, stop. See [device/session.md](../device/session.md) and
[device/codec.md](../device/codec.md).
