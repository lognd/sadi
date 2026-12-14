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

The two `.hex` images in the v2.7 kit are byte-identical to the loose copies
listed above. The text of LIB 3.0 is also in
[vendor-lib30-reference.txt](vendor-lib30-reference.txt).

## Gaps

- `momLab.dll` v1.003 is **not** among these files. The statements in
  [protocol.md](protocol.md) tagged `[DLL]` for the v1.003 protocol came from a
  copy that is no longer held, so they cannot be re-checked from `sadi-ref/`.
  Statements tagged `[FW]` can be re-checked against the MOM image.
- The pendulum image has not been analysed.
- The Spec is titled "SADI 2"; no document specific to board revision 2.7 is
  held.
