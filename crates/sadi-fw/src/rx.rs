//! Host command parser: the fixed 62-byte frame with resync.

use crate::{COMMAND_LEN, SYNC, TAIL};

/// A decoded host command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Opcode 1: configure the four ADC ranges (raw ADS8688 codes) and start streaming.
    Start {
        /// Range codes for channels 0..3, passed to the ADC verbatim.
        ranges: [u8; 4],
    },
    /// Opcode 2: stop streaming and acknowledge.
    Stop,
    /// Opcode 3: software reset.
    Reset,
    /// Opcode 4: reply with the version packet.
    Query,
}

/// Byte-at-a-time parser; mirrors the firmware main loop (protocol.md section 2).
///
/// Bytes outside a frame other than `0x55` are discarded. After `0x55`, 61 more
/// bytes are collected and the frame is accepted only if its last four bytes are
/// the tail. On a tail mismatch the buffer is rescanned for another `0x55` and
/// the remainder shifted down, so a command overlapping junk is still found.
#[derive(Debug, Clone)]
pub struct CommandParser {
    buf: [u8; COMMAND_LEN],
    len: usize,
}

impl Default for CommandParser {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandParser {
    /// An empty parser.
    pub const fn new() -> Self {
        Self {
            buf: [0; COMMAND_LEN],
            len: 0,
        }
    }

    /// Bytes currently held for an unfinished frame.
    pub const fn pending(&self) -> usize {
        self.len
    }

    /// Discard any partial frame.
    pub fn reset(&mut self) {
        self.len = 0;
    }

    /// Feed one received byte; returns a command when a valid frame completes.
    /// Frames with opcode 0 or above 4 are consumed and ignored.
    pub fn push(&mut self, byte: u8) -> Option<Command> {
        if self.len == 0 {
            if byte == SYNC {
                self.buf[0] = byte;
                self.len = 1;
            }
            return None;
        }
        self.buf[self.len] = byte;
        self.len += 1;
        if self.len < COMMAND_LEN {
            return None;
        }
        if self.buf[COMMAND_LEN - 4..] == TAIL {
            self.len = 0;
            return self.decode();
        }
        // Tail mismatch: find the next sync byte after the first and shift down.
        match self.buf[1..].iter().position(|&b| b == SYNC) {
            Some(i) => {
                let from = i + 1;
                self.buf.copy_within(from.., 0);
                self.len = COMMAND_LEN - from;
            }
            None => self.len = 0,
        }
        None
    }

    fn decode(&self) -> Option<Command> {
        match self.buf[1] {
            1 => Some(Command::Start {
                ranges: [self.buf[2], self.buf[3], self.buf[4], self.buf[5]],
            }),
            2 => Some(Command::Stop),
            3 => Some(Command::Reset),
            4 => Some(Command::Query),
            _ => None,
        }
    }
}
