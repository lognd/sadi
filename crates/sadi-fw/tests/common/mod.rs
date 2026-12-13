//! Shared test fixtures: a recording fake board and vector helpers.
#![allow(dead_code, missing_docs)]

use std::collections::VecDeque;

use sadi_fw::{Hal, RawSample};
use serde_json::Value;

/// One observable action on the fake board, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ev {
    AdcCommand(u16),
    AdcRegister(u8, u8),
    Delay(u16),
    TimerStart,
    TimerStop,
    Led(bool),
    Reset,
}

#[derive(Default)]
pub struct FakeBoard {
    pub rx: VecDeque<u8>,
    pub tx: Vec<u8>,
    pub flushes: usize,
    pub events: Vec<Ev>,
    pub samples: VecDeque<RawSample>,
    pub din: u8,
    pub counter: u32,
}

impl Hal for FakeBoard {
    fn fifo_read(&mut self) -> Option<u8> {
        self.rx.pop_front()
    }
    fn fifo_write(&mut self, byte: u8) {
        self.tx.push(byte);
    }
    fn fifo_flush(&mut self) {
        self.flushes += 1;
    }
    fn adc_command(&mut self, command: u16) {
        self.events.push(Ev::AdcCommand(command));
    }
    fn adc_write_register(&mut self, address: u8, value: u8) {
        self.events.push(Ev::AdcRegister(address, value));
    }
    fn read_sample(&mut self) -> RawSample {
        self.samples.pop_front().unwrap_or_else(|| {
            self.counter += 1;
            RawSample {
                encoder: self.counter as i32,
                adc: [self.counter as u16; 4],
            }
        })
    }
    fn digital_inputs(&mut self) -> u8 {
        self.din
    }
    fn timer_start(&mut self) {
        self.events.push(Ev::TimerStart);
    }
    fn timer_stop(&mut self) {
        self.events.push(Ev::TimerStop);
    }
    fn run_led(&mut self, on: bool) {
        self.events.push(Ev::Led(on));
    }
    fn delay_ms(&mut self, ms: u16) {
        self.events.push(Ev::Delay(ms));
    }
    fn system_reset(&mut self) {
        self.events.push(Ev::Reset);
    }
}

impl FakeBoard {
    pub fn send(&mut self, bytes: &[u8]) {
        self.rx.extend(bytes.iter().copied());
    }
    pub fn take_tx(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.tx)
    }
}

pub fn vectors() -> Value {
    let raw = include_str!("../../../../docs/protocol-vectors.json");
    let v: Value = serde_json::from_str(raw).expect("vectors parse");
    v["v1_003_mom"].clone()
}

pub fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex"))
        .collect()
}

pub fn named<'a>(list: &'a Value, name: &str) -> &'a Value {
    list.as_array()
        .expect("array")
        .iter()
        .find(|e| e["name"] == name)
        .expect("named vector")
}

/// A host command frame: `55 op payload.. 00.. AA 55 AA 55`.
pub fn command(op: u8, payload: &[u8]) -> Vec<u8> {
    let mut f = vec![0u8; 62];
    f[0] = 0x55;
    f[1] = op;
    f[2..2 + payload.len()].copy_from_slice(payload);
    f[58..].copy_from_slice(&[0xAA, 0x55, 0xAA, 0x55]);
    f
}
