# Hardware map for a sadi-fw HAL

Source: [../docs/protocol.md](../docs/protocol.md) sections 1 and 3. Unverified
against a board; see [../docs/hardware-verification.md](../docs/hardware-verification.md).

| Function | Resource |
|---|---|
| FIFO data bus | VPORT0 = PORTA, 8 bits |
| FIFO WR# / RD# | PORTF bit 6 / bit 7 |
| FIFO RXF# / TXE# | PORTB bit 6 / bit 7 |
| FIFO send-immediate (SIWU) | PORTB bit 1, pulsed by `fifo_flush` |
| ADC link | USARTF0 in SPI master mode, CS on PORTF bit 0 |
| Encoder | TCC0 quadrature decode on PE2/PE3 |
| Sample timer | TCD1, PER = 639 at 32 MHz: 50 kHz, 50 samples per packet |
| Digital inputs | PORTD, one byte per packet |

Each `Hal` method maps to one resource: `fifo_read`/`fifo_write` to the FIFO
handshake, `adc_command`/`adc_write_register` to USARTF0, `read_sample` to a
TCC0 count plus four ADC conversions, `digital_inputs` to PORTD,
`timer_start`/`timer_stop` to TCD1 (its overflow calls `Device::on_tick`).
