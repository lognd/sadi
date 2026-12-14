# 3. Flash it

Status: current

This is the vendor procedure from `readme.txt` in the v2.7 kit. It programs the
board over its USB cable through the bootloader; no external programmer is
needed. This project has not yet run it on a board (row 20 of
[hardware verification](../hardware-verification.md)).

**It erases the chip.** Have the image you want to restore before you start.
Disconnect live signal sources.

1. Move the slide switch so that the red boot LED lights.
2. Unplug and replug USB, or press the MCU reset button. The chip is now in the
   bootloader.
3. From the unpacked kit directory, program it:

   ```
   avrdude -p ATxmega64A3U -c flip2 -e -U SADI_MOM_v1.003.hex
   ```

   The kit's `EML3301C_prog.bat` runs exactly this. `EML4314C_prog.bat` flashes
   `SADI_Pendulum_CC_v1.115.hex` instead.
4. Move the slide switch back so the red LED is off.
5. Unplug and replug USB, or press reset, to start the new firmware.

`avrdude` checks what it wrote and reports an error if it differs.

## If the bootloader is not found

`flip2` talks to the bootloader as a USB DFU device, which needs a driver that
libusb can use. The vendor's `Bootloader+GUI.zip` ships libusb files and an
installer script. That script copies drivers into the Windows system folders
with administrator rights: read it before running it. Which driver current
Windows versions need is unverified.

The MOM LabVIEW kit from EML3301C has a second installer,
`OOTB_Libusb_install_RUN_THIS.bat`, which asks for administrator rights and
copies `libusb0.dll` and `libusb0.sys` into the system folders. Its flashing
script, `prog_RUN_THIS_SECOND_THEN_DONE.bat`, runs the same `avrdude` command
as step 3.

## Linux

Install the udev rules so the board is usable without root:

```sh
sudo cp packaging/udev/99-sadi.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
sudo usermod -aG dialout $USER
```

These rules cover the FTDI bridge. They do not cover the bootloader, so run
`avrdude` with `sudo` if it reports a permission error. Both are unverified on
hardware.
