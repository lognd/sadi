# 7. Troubleshooting

Status: current

- **Red boot LED lit and no answer:** the board is in the bootloader. Move the
  switch back and replug (tutorial 3).
- **`avrdude` finds no device:** check the switch, replug, then see the driver
  note in [tutorial 3](03-flash.md).
- **Port not listed:** check the FTDI driver (Windows) or the udev rules and
  group membership (Linux), then replug.
- **No answer to Query:** the board may run the 3.41 image, which uses another
  protocol and ignores v1.003 commands (protocol.md section 9; see
  [device/v3.md](../device/v3.md)).
- **Missing or garbled packets:** the decoder resynchronises on `55` and the
  tail ([device/codec.md](../device/codec.md)). The vendor DLL discards its
  buffer when more than 4096 bytes are waiting (protocol.md section 1), so read
  continuously.
- **Unexpected voltages:** check the range code sent in Start and that the input
  is inside that range.
- **Bad image flashed:** repeat [tutorial 3](03-flash.md) with a known good
  image.
