//! The device state machine: boot, command handling and the sample tick.

use crate::ads8688::{CMD_AUTO_RST, CMD_RST, REG_RANGE_CH0};
use crate::hal::Hal;
use crate::rx::{Command, CommandParser};
use crate::state;
use crate::tx::{write_stop_ack, write_version, DataStream};

/// Settling time the firmware leaves after the ADC reset and after the range writes.
const ADC_SETTLE_MS: u16 = 1;

/// Firmware core bound to a board.
///
/// Call [`Device::boot`] once, [`Device::poll`] from the main loop and
/// [`Device::on_tick`] from the TCD1 overflow interrupt. On the target `poll`
/// and `on_tick` must not run concurrently: `Query` replies sent from `poll` are
/// wrapped in a critical section by the HAL user, and while streaming a reply is
/// deferred to the next packet boundary (see [`Device::poll`]).
pub struct Device<H: Hal> {
    hal: H,
    state: u8,
    parser: CommandParser,
    stream: DataStream,
    query_pending: bool,
}

impl<H: Hal> Device<H> {
    /// Wrap a HAL. Nothing is sent until [`Device::boot`].
    pub fn new(hal: H) -> Self {
        Self {
            hal,
            state: state::BOOTED,
            parser: CommandParser::new(),
            stream: DataStream::new(),
            query_pending: false,
        }
    }

    /// Boot sequence tail: state 1, counters cleared, version packet sent once.
    pub fn boot(&mut self) {
        self.state = state::BOOTED;
        self.parser.reset();
        self.stream.restart();
        self.query_pending = false;
        self.hal.timer_stop();
        self.hal.run_led(false);
        write_version(&mut self.hal, self.state);
    }

    /// Current device state byte (1 booted, 2 stopped, 3 running).
    pub fn state(&self) -> u8 {
        self.state
    }

    /// Borrow the HAL (tests inspect their fake through this).
    pub fn hal(&self) -> &H {
        &self.hal
    }

    /// Mutably borrow the HAL.
    pub fn hal_mut(&mut self) -> &mut H {
        &mut self.hal
    }

    /// Message counter the next data header will carry.
    pub fn msg_count(&self) -> u32 {
        self.stream.msg_count()
    }

    /// Override the message counter (diagnostics and tests).
    pub fn set_msg_count(&mut self, n: u32) {
        self.stream.set_msg_count(n);
    }

    /// Main-loop step: drain the receive FIFO and act on completed commands.
    ///
    /// Design decisions beyond the documented behaviour (hardware verification
    /// row 5 will confirm or revise them): a Query while a data packet is
    /// half written is answered at the next packet boundary so the stream stays
    /// parseable; Stop still truncates immediately, as protocol.md section 3.4
    /// documents.
    pub fn poll(&mut self) {
        while let Some(b) = self.hal.fifo_read() {
            if let Some(cmd) = self.parser.push(b) {
                self.handle(cmd);
            }
        }
    }

    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Start { ranges } => self.start(ranges),
            Command::Stop => {
                self.hal.timer_stop();
                self.hal.run_led(false);
                self.state = state::STOPPED;
                self.query_pending = false;
                self.stream.restart();
                write_stop_ack(&mut self.hal, self.state);
            }
            Command::Reset => {
                self.hal.system_reset();
                // Unreachable on the target; a host fake returns and reboots here.
                self.boot();
            }
            Command::Query => {
                if self.state == state::RUNNING && !self.stream.at_boundary() {
                    self.query_pending = true;
                } else {
                    write_version(&mut self.hal, self.state);
                }
            }
        }
    }

    fn start(&mut self, ranges: [u8; 4]) {
        // A repeated Start re-runs the whole ADC sequence, as the original does.
        self.hal.timer_stop();
        self.hal.adc_command(CMD_RST);
        self.hal.delay_ms(ADC_SETTLE_MS);
        for (i, r) in ranges.iter().enumerate() {
            self.hal.adc_write_register(REG_RANGE_CH0 + i as u8, *r);
        }
        self.hal.delay_ms(ADC_SETTLE_MS);
        self.hal.adc_command(CMD_AUTO_RST);
        self.stream.restart();
        self.query_pending = false;
        self.state = state::RUNNING;
        self.hal.run_led(true);
        self.hal.timer_start();
    }

    /// Sample-timer interrupt body: stream one sample while running.
    pub fn on_tick(&mut self) {
        if self.state != state::RUNNING {
            return;
        }
        if self.stream.tick(&mut self.hal, self.state) && self.query_pending {
            self.query_pending = false;
            write_version(&mut self.hal, self.state);
        }
    }
}
