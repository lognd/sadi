# 4. Connect and verify

Status: current

The FTDI bridge needs a driver. The vendor specifies the FTDI D2XX driver (Spec
page 3; installer in
[CDM212364_Setup.zip](https://www.ootbelec.com/s/CDM212364_Setup.zip), from the
vendor). The bridge's description string is
`SADI 2.0 A` or `SADI 2.0` ([protocol.md](../protocol.md) section 1). `hwprobe`
opens it as a serial port.

Plug the board in with the boot switch off (red LED dark), then:

```sh
cargo run -p sadi-proto --example hwprobe -- enumerate
cargo run -p sadi-proto --example hwprobe -- query --port <PORT>
```

`query` sends only the Query command. The MOM image answers with a 612-byte
version packet whose bytes 8 to 11 are `00 01 00 03`, meaning 1.003
(protocol.md section 3.1). Reset is never sent without `--allow-reset`.

No board? Replace `--port <PORT>` with `--sim clean`. All options are in
[device/hwprobe.md](../device/hwprobe.md).
