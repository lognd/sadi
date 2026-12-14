# 4. Connect and verify

Status: current

The FTDI bridge needs a driver. The vendor specifies the FTDI D2XX driver (Spec
page 3; installer in
[CDM212364_Setup.zip](https://www.ootbelec.com/s/CDM212364_Setup.zip), from the
vendor). The bridge's description string is
`SADI 2.0 A` or `SADI 2.0` ([protocol.md](../protocol.md) section 1). `hwprobe`
opens it as a serial port.

On Windows the driver normally installs when the board is first plugged in. If
it does not, run the installer as administrator, then plug the board in: the
install is not complete until the hardware has been connected. Antivirus
software may block the installer. The EML3301C MOM kit carries the same
driver release under `FTDI_Drivers_for_SADI/`, and a newer one,
`CDM2123620_Setup.zip`, is listed in [sources](../sources.md).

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

## LabVIEW

The course route is the EML3301C MOM kit: open `SADI_MOM_V1_2_start.vi`, and restart
LabVIEW if the driver was installed while it was open. The course material
behind these driver notes does not support macOS. This project has not run the
kit.
