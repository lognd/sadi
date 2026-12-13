# 3. Flash it

Status: blocked until an AVR image exists (see [firmware/build.md](../../firmware/build.md))

Needs an Atmel/Microchip PDI programmer connected to the board's PDI header and
a tool such as `avrdude` (part `x64a3u`).

```
avrdude -c atmelice_pdi -p x64a3u -U flash:w:firmware/images/<image>.hex:i
avrdude -c atmelice_pdi -p x64a3u -U flash:v:firmware/images/<image>.hex:i
```

The second command verifies. Programmer name depends on your hardware; use
`avrdude -c ?` to list them. Do not flash with inputs connected to a live
signal source.

On Linux install the udev rules so the board is usable without root:

```
sudo cp packaging/udev/99-sadi.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
sudo usermod -aG dialout $USER
```

These rules are unverified on real hardware; see
[hardware-verification.md](../hardware-verification.md).
