# 1. What the SADI is

Status: current

The SADI is a USB data-acquisition board built around an ATxmega64A3U, with an
FTDI bridge to the computer. The vendor specification (Spec, see
[sources](../sources.md); it is titled "SADI 2") lists:

| Feature | Value | Spec page |
|---|---|---|
| Analog inputs | 4 differential, 14-bit, -10 V to 10 V, gains 1x, 2x, 4x, 8x, 16x | 3, 5 |
| Analog outputs | 2 single-ended, 12-bit, 0 to 5.0 V | 3, 5 |
| Digital pins | 12 (D0-D11), each input or output | 4, 5 |
| Quadrature encoders | up to 2 | 5 |
| Servo outputs | 4 at 50 Hz | 5 |
| PWM outputs | 4, 10-bit duty | 5 |
| Reference voltage | 4.096 V, about 15 mA | 3 |
| Idle current | about 70 mA | 3 |

Revision 2.7 connects over USB-C (course commissioning handout, see
[sources](../sources.md)).

What you can use depends on the firmware on the board:

| Image | Used by | Reads |
|---|---|---|
| `SADI_MOM_v1.003.hex` | `momLab.dll` | 4 ADC channels, 1 encoder, one byte of digital inputs; 50 samples per 612-byte packet, 1000 packets per second ([protocol.md](../protocol.md) section 3) |
| `SADI_Pendulum_CC_v1.115.hex` | pendulum lab | not analysed |
| `SADI-3.41HS.hex` | `SADI_FW3.dll` | configurable: 2 encoders, outputs, PWM (protocol.md section 8) |

These tutorials follow the MOM image.
