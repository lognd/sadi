//! ADS8688-family command frames used by the firmware.

/// `RST` command: return the converter to power-on defaults (protocol.md section 2).
pub const CMD_RST: u16 = 0x8500;
/// `AUTO_RST` command: start auto-scan from the first channel.
pub const CMD_AUTO_RST: u16 = 0xA000;
/// First per-channel input-range register (channels 0..3 at 0x05..0x08).
pub const REG_RANGE_CH0: u8 = 0x05;

/// Frame that writes `value` to program register `address`
/// (bits 15..9 address, bit 8 write, bits 7..0 data). Taken from the
/// datasheet layout, not from the vendor image: see docs/hardware-verification.md.
pub const fn write_register_frame(address: u8, value: u8) -> u16 {
    ((address as u16) << 9) | 0x100 | value as u16
}
