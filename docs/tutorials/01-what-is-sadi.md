# 1. What the SADI is

Status: current

The SADI is a teaching-lab data-acquisition board. An ATxmega64A3U samples four
ADC channels, two quadrature encoders and digital inputs, and streams
fixed-size packets (612 bytes at up to 1000 per second on the v1.003 firmware)
to the host through an FTDI bridge, which enumerates as "SADI 2.0 A".

The firmware is a small state machine: it waits for commands, answers a query
with its version, and while running streams data packets until stopped.
Details are in [protocol.md](../protocol.md) sections 1 to 6.
