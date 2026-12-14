//! Device packet writers. Packets are streamed byte by byte, so the 4 KB RAM of
//! the target never holds a 612-byte frame.

use crate::hal::Hal;
use crate::{ptype, FW_MAJOR, FW_MINOR, PACKET_LEN, SAMPLES_PER_PACKET, SYNC, TAIL};

fn fill<H: Hal>(hal: &mut H, n: usize) {
    for _ in 0..n {
        hal.fifo_write(0);
    }
}

/// Write a 612-byte version packet (type 4) carrying `state`.
pub fn write_version<H: Hal>(hal: &mut H, state: u8) {
    hal.fifo_write(SYNC);
    hal.fifo_write(ptype::VERSION);
    hal.fifo_write(state);
    hal.fifo_write(0);
    fill(hal, 4); // msgCount bytes are always zero in this packet type
    for b in FW_MAJOR
        .to_be_bytes()
        .into_iter()
        .chain(FW_MINOR.to_be_bytes())
    {
        hal.fifo_write(b);
    }
    fill(hal, PACKET_LEN - 12 - TAIL.len());
    for b in TAIL {
        hal.fifo_write(b);
    }
    hal.fifo_flush();
}

/// Write a 612-byte Stop acknowledge (type 2) carrying `state`.
pub fn write_stop_ack<H: Hal>(hal: &mut H, state: u8) {
    hal.fifo_write(SYNC);
    hal.fifo_write(ptype::STOP_ACK);
    hal.fifo_write(state);
    hal.fifo_write(0);
    fill(hal, PACKET_LEN - 4 - TAIL.len());
    for b in TAIL {
        hal.fifo_write(b);
    }
    hal.fifo_flush();
}

/// Phase machine of the data stream: one [`DataStream::tick`] per sample.
///
/// A packet is the 8-byte header on the first tick, then 12 bytes per tick
/// (encoder `i32` little-endian, four ADC words big-endian), then the tail
/// after the 50th. The target's ISR chunks the same bytes differently because
/// the SPI results are pipelined; the byte stream seen by the host is identical.
#[derive(Debug, Clone, Copy, Default)]
pub struct DataStream {
    phase: u8,
    msg_count: u32,
}

impl DataStream {
    /// Stream at phase 0 with a zero message counter.
    pub const fn new() -> Self {
        Self {
            phase: 0,
            msg_count: 0,
        }
    }

    /// Restart at a packet boundary with `msg_count` zero (done on Start).
    pub fn restart(&mut self) {
        *self = Self::new();
    }

    /// True between packets (next tick writes a header).
    pub const fn at_boundary(&self) -> bool {
        self.phase == 0
    }

    /// Message counter the next header will carry.
    pub const fn msg_count(&self) -> u32 {
        self.msg_count
    }

    /// Override the message counter (diagnostics and tests).
    pub fn set_msg_count(&mut self, n: u32) {
        self.msg_count = n;
    }

    /// Emit one sample tick; returns true when this tick completed a packet.
    pub fn tick<H: Hal>(&mut self, hal: &mut H, state: u8) -> bool {
        if self.phase == 0 {
            let din = hal.digital_inputs();
            hal.fifo_write(SYNC);
            hal.fifo_write(ptype::DATA);
            hal.fifo_write(state);
            hal.fifo_write(din);
            for b in self.msg_count.to_le_bytes() {
                hal.fifo_write(b);
            }
        }
        let s = hal.read_sample();
        for b in s.encoder.to_le_bytes() {
            hal.fifo_write(b);
        }
        for w in s.adc {
            for b in w.to_be_bytes() {
                hal.fifo_write(b);
            }
        }
        self.phase += 1;
        if self.phase == SAMPLES_PER_PACKET {
            for b in TAIL {
                hal.fifo_write(b);
            }
            hal.fifo_flush();
            self.phase = 0;
            self.msg_count = self.msg_count.wrapping_add(1);
            true
        } else {
            false
        }
    }
}
