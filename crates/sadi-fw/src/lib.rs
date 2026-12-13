//! SADI v1.003 MOM firmware core.
//!
//! Hardware-independent logic of the board firmware, rebuilt from
//! `docs/protocol.md` and checked against `docs/protocol-vectors.json`: the
//! host command parser, the device packet writers, the data-stream phase
//! machine and the device state machine. Everything touching a pin, timer or
//! SPI peripheral sits behind the [`Hal`] trait so the same code runs on the
//! ATxmega64A3U (with a thin register-level HAL, see `firmware/hardware-map.md`)
//! and on the host under test.
//!
//! The crate is `no_std`, allocation free and `forbid(unsafe_code)`.
#![no_std]
#![forbid(unsafe_code)]

pub mod ads8688;
pub mod device;
pub mod hal;
pub mod rx;
pub mod tx;

pub use device::Device;
pub use hal::{Hal, RawSample};
pub use rx::{Command, CommandParser};

/// Sync byte that starts every command and every device packet.
pub const SYNC: u8 = 0x55;
/// Four-byte tail that ends every command and every device packet.
pub const TAIL: [u8; 4] = [0xAA, 0x55, 0xAA, 0x55];
/// Host-to-device command length in bytes.
pub const COMMAND_LEN: usize = 62;
/// Device-to-host packet length in bytes.
pub const PACKET_LEN: usize = 612;
/// ADC samples carried by one data packet.
pub const SAMPLES_PER_PACKET: u8 = 50;
/// Firmware major version reported in the version packet.
pub const FW_MAJOR: u16 = 1;
/// Firmware minor version (thousandths) reported in the version packet.
pub const FW_MINOR: u16 = 3;

/// CPU clock in hertz (32 MHz internal RC with DFLL).
pub const F_CPU_HZ: u32 = 32_000_000;
/// TCD1 period register value: one sample tick every `TIMER_PERIOD + 1` cycles.
pub const TIMER_PERIOD: u16 = 639;
/// Sample rate in hertz derived from the clock and the timer period (50 kHz).
pub const SAMPLE_RATE_HZ: u32 = F_CPU_HZ / (TIMER_PERIOD as u32 + 1);

/// Device state byte values carried in byte 2 of every device packet.
pub mod state {
    /// Booted, no Start received yet.
    pub const BOOTED: u8 = 1;
    /// Stopped by a Stop command.
    pub const STOPPED: u8 = 2;
    /// Streaming data packets.
    pub const RUNNING: u8 = 3;
}

/// Device packet type byte values (byte 1).
pub mod ptype {
    /// Stop acknowledge.
    pub const STOP_ACK: u8 = 2;
    /// Version / boot packet.
    pub const VERSION: u8 = 4;
    /// Data packet.
    pub const DATA: u8 = 5;
}
