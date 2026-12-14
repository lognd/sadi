//! The hardware seam: everything the firmware needs from the board.

/// One raw acquisition: the encoder position and the four ADC result words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RawSample {
    /// Encoder position (TCC0.CNT low word plus the software overflow word).
    pub encoder: i32,
    /// Raw 16-bit ADS8688 codes for channels 0..3.
    pub adc: [u16; 4],
}

/// Board services used by the firmware core.
///
/// On the target each method maps to a register sequence listed in
/// `firmware/hardware-map.md`; in tests a recording fake implements it.
pub trait Hal {
    /// Next received FIFO byte, or `None` when RXF# is high (queue empty).
    fn fifo_read(&mut self) -> Option<u8>;
    /// Write one byte to the FIFO (blocks on TXE# on the target).
    fn fifo_write(&mut self, byte: u8);
    /// Pulse SIWU so the bridge sends what it holds now; called after each packet.
    fn fifo_flush(&mut self);
    /// Send a 16-bit command frame to the ADC (`RST`, `AUTO_RST`).
    fn adc_command(&mut self, command: u16);
    /// Write one ADC program register.
    fn adc_write_register(&mut self, address: u8, value: u8);
    /// Latest conversion result and encoder position, taken at the sample tick.
    fn read_sample(&mut self) -> RawSample;
    /// Digital input port byte (PORTD pins 0..7).
    fn digital_inputs(&mut self) -> u8;
    /// Start the sample timer (TCD1) from count zero.
    fn timer_start(&mut self);
    /// Stop the sample timer and clear its count.
    fn timer_stop(&mut self);
    /// Run LED.
    fn run_led(&mut self, on: bool);
    /// Busy-wait for `ms` milliseconds.
    fn delay_ms(&mut self, ms: u16);
    /// Trigger a software reset (RST.CTRL = SWRST). On the target this never returns.
    fn system_reset(&mut self);
}
