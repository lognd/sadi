# Reference sources

Status: current

Facts in this repository trace to one of the files below, to
[protocol.md](protocol.md) (static analysis, with addresses) or to a vector in
[protocol-vectors.json](protocol-vectors.json). The vendor files are kept
locally in `sadi-ref/`, which git ignores: they are vendor binaries and are not
redistributed here. All of them are offered by the vendor, Out of the Box
Electronics, on <https://www.ootbelec.com/store/p/sadi>. The SHA-256 column
identifies the exact copy used; each link below served a byte-identical file
on 2026-12-14. The vendor may replace a file, so compare the hash.

| Cited as | Local file | Vendor download | SHA-256 |
|---|---|---|---|
| Spec | `SADI+2+Specifications.pdf` | [SADI-2-Specifications.pdf](https://www.ootbelec.com/s/SADI-2-Specifications.pdf) | `31db3d02395eb3379fe723cdb7497546f178c373eb480e0d17dbcff282325446` |
| LIB 3.0 | `LIB+3.0+Reference.pdf` | [LIB-30-Reference.pdf](https://www.ootbelec.com/s/LIB-30-Reference.pdf) | `32e1a5059e0ee45553735294d1af96c20b028947e19938aab9856b3637d76aa1` |
| v2.7 kit | `SADI+2.7+firmware+and+avrdude+8+x64.zip` | [SADI-27-firmware-and-avrdude-8-x64-2dan.zip](https://www.ootbelec.com/s/SADI-27-firmware-and-avrdude-8-x64-2dan.zip) | `33ba881d4998797f10da3e9cd82ee27424aff2571782d44e3fccae4dd03675c6` |
| MOM image | `SADI_MOM_v1.003.hex` | [SADI_MOM_v1003.hex](https://www.ootbelec.com/s/SADI_MOM_v1003.hex) | `c7a01ec6b821fb9399856498d0927049031f24bf0ae927f0db4e1ab6a2281eed` |
| Pendulum image | `SADI_Pendulum_CC_v1.115.hex` | [SADI_Pendulum_CC_v1115.hex](https://www.ootbelec.com/s/SADI_Pendulum_CC_v1115.hex) | `12e6e11cafd8d13e8b37c938cde205191dd3634d975ee0ae8574eac716a0b357` |
| 3.41 image | `SADI-3.41HS.hex` | [SADI-341HS.hex](https://www.ootbelec.com/s/SADI-341HS.hex) | `51c73059d5ae774811f7159b7c305bafe51d84cd435fd8e06c32543ea86e95f7` |
| v3 DLL | `SADI_FW3.dll` | [SADI_FW3.dll](https://www.ootbelec.com/s/SADI_FW3.dll) | `a894d1344955216a0da473157807dff58de1e4d39dc6201ab4593e84fe03dac3` |
| LabVIEW library | `SADI+LVLib.zip` | [SADI-LVLib.zip](https://www.ootbelec.com/s/SADI-LVLib.zip) | `de4d33efc655d1762647c9dd2b8def6b12a56c9058bd8bb061b8cd1fdacdc5dd` |
| Bootloader GUI | `Bootloader+GUI.zip` | [Bootloader-GUI.zip](https://www.ootbelec.com/s/Bootloader-GUI.zip) | `111aa695941e92b59c06f89219b919d80b2dbfe21729ece4ac4208c529d6edf3` |
| FTDI driver | `CDM212364_Setup.zip` | [CDM212364_Setup.zip](https://www.ootbelec.com/s/CDM212364_Setup.zip) | `10c399ac784d2b68b1bb2ba598bab7fe00cfdfd267b4cc14a3e3240fe9499fb1` |
| MOM V1.2 kit | `SADI_MOM_V1_2.zip` | not on the store page | `b21c625bf70f59bf5300c97aae9230b40fc73c2b7f5463a5c55ef21a1104739b` |
| FTDI driver 2.12.36.20 | `CDM2123620_Setup.zip` | not on the store page | `e412945bb98f96b3296a89a549e6b617129e5481e0be2fe5410247857c507796` |
| Commissioning | `Hardware Commissioning Instructions SADI DAQ FTDI EML3301c V25_3.pdf` | course handout, not public | `f8f22d1783a8df98b4be0a8f85db2f5517abafa8a234f88d983c4c6e02a95066` |

The two `.hex` images in the v2.7 kit are byte-identical to the loose copies
listed above. The text of LIB 3.0 is also in
[vendor-lib30-reference.txt](vendor-lib30-reference.txt).

## Inside the MOM V1.2 kit

A LabVIEW kit (`SADI_MOM_V1_2_start.vi` and its VIs), an FTDI driver
installer, a libusb installer for the flash updater, and:

| File | Note | SHA-256 |
|---|---|---|
| `LVLib/momLab.dll` | Host library, v1.003 | `844a8fbec651c97ea715c70ca7d19915d805afe4098b41200a07ac3b8b72e782` |
| `LVLib/example_main.c` | C example of the host sequence | `aaee455f5ed8dc8d7fd3ec0d75733bede458ffbf5ac7a9ad6db17efd531da6ed` |
| `SADI_FIRMWARE/.../SADI_MOM_v1.003.hex` | Byte-identical to the MOM image above | `c7a01ec6b821fb9399856498d0927049031f24bf0ae927f0db4e1ab6a2281eed` |

## Gaps

- The `momLab.dll` in the MOM V1.2 kit is taken to be the one analysed in
  [protocol.md](protocol.md): on 2026-12-14 its function addresses, FTD2XX
  import ordinals and the version, latency, range-mask, purge-limit and
  packet-length constants matched. No hash of the analysed copy was kept, and
  the other `[DLL]` statements were not re-checked.
- The pendulum image has not been analysed.
- The Spec is titled "SADI 2"; no document specific to board revision 2.7 is
  held.
