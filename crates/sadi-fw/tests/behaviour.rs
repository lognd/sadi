//! Device state machine, framing resync and streaming behaviour.
#![forbid(unsafe_code)]

mod common;

use common::{command, Ev, FakeBoard};
use proptest::prelude::*;
use sadi_fw::{Command, CommandParser, Device, PACKET_LEN, TAIL};

fn booted() -> Device<FakeBoard> {
    let mut d = Device::new(FakeBoard::default());
    d.boot();
    d.hal_mut().take_tx();
    d
}

fn run(d: &mut Device<FakeBoard>, bytes: &[u8]) {
    d.hal_mut().send(bytes);
    d.poll();
}

// frob:ticket 01M9R24Z42Z9T4FGF5BY1Z7K4R
// frob:tests crates/sadi-fw/src/device.rs::Device.poll
#[test]
fn start_runs_the_adc_sequence_in_order() {
    let mut d = booted();
    d.hal_mut().events.clear();
    run(&mut d, &command(1, &[0, 5, 11, 15]));
    assert_eq!(
        d.hal().events,
        vec![
            Ev::TimerStop,
            Ev::AdcCommand(0x8500),
            Ev::Delay(1),
            Ev::AdcRegister(5, 0),
            Ev::AdcRegister(6, 5),
            Ev::AdcRegister(7, 11),
            Ev::AdcRegister(8, 15),
            Ev::Delay(1),
            Ev::AdcCommand(0xA000),
            Ev::Led(true),
            Ev::TimerStart,
        ]
    );
    assert_eq!(d.state(), 3);
    assert!(d.hal().tx.is_empty(), "Start has no explicit ack");
}

// frob:ticket 01M9R24Z42Z9T4FGF5BY1Z7K4R
// frob:tests crates/sadi-fw/src/device.rs::Device.on_tick
#[test]
fn first_data_packet_carries_state_3_and_counts_from_zero() {
    let mut d = booted();
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    for _ in 0..100 {
        d.on_tick();
    }
    let tx = d.hal_mut().take_tx();
    assert_eq!(tx.len(), 2 * PACKET_LEN);
    for (i, p) in tx.chunks(PACKET_LEN).enumerate() {
        assert_eq!(&p[..3], &[0x55, 5, 3]);
        assert_eq!(u32::from_le_bytes(p[4..8].try_into().unwrap()), i as u32);
        assert_eq!(&p[PACKET_LEN - 4..], &TAIL);
    }
    assert_eq!(d.hal().flushes, 3, "boot packet plus two data packets");
}

#[test]
fn ticks_do_nothing_unless_running() {
    let mut d = booted();
    d.on_tick();
    assert!(d.hal().tx.is_empty());
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    run(&mut d, &command(2, &[]));
    d.hal_mut().take_tx();
    d.on_tick();
    assert!(d.hal().tx.is_empty());
}

// frob:ticket 01M9R24Z42Z9T4FGF5BY1Z7K4R
// frob:tests crates/sadi-fw/src/device.rs::Device.poll
#[test]
fn stop_mid_packet_truncates_then_acks() {
    let mut d = booted();
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    for _ in 0..20 {
        d.on_tick();
    }
    let partial = d.hal_mut().take_tx().len();
    assert_eq!(partial, 8 + 20 * 12);
    d.hal_mut().events.clear();
    run(&mut d, &command(2, &[]));
    assert_eq!(d.hal().events, vec![Ev::TimerStop, Ev::Led(false)]);
    let ack = d.hal_mut().take_tx();
    assert_eq!(ack.len(), PACKET_LEN);
    assert_eq!(&ack[..4], &[0x55, 2, 2, 0]);
    assert_eq!(d.state(), 2);
}

#[test]
fn restart_after_stop_begins_on_a_packet_boundary() {
    let mut d = booted();
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    for _ in 0..7 {
        d.on_tick();
    }
    run(&mut d, &command(2, &[]));
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    d.hal_mut().take_tx();
    d.on_tick();
    let tx = d.hal_mut().take_tx();
    assert_eq!(&tx[..3], &[0x55, 5, 3]);
    assert_eq!(d.msg_count(), 0);
}

// frob:ticket 01M9R24Z42Z9T4FGF5BY1Z7K4R
// frob:tests crates/sadi-fw/src/device.rs::Device.poll
#[test]
fn reset_reboots_and_announces_state_1() {
    let mut d = booted();
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    d.hal_mut().events.clear();
    run(&mut d, &command(3, &[]));
    assert!(d.hal().events.contains(&Ev::Reset));
    assert_eq!(d.state(), 1);
    let tx = d.hal_mut().take_tx();
    assert_eq!(tx.len(), PACKET_LEN);
    assert_eq!(&tx[..3], &[0x55, 4, 1]);
    assert_eq!(&tx[8..12], &[0, 1, 0, 3]);
}

#[test]
fn query_answers_with_current_state_in_every_state() {
    let mut d = booted();
    for (cmd, st) in [
        (None, 1u8),
        (Some(command(1, &[1; 4])), 3),
        (Some(command(2, &[])), 2),
    ] {
        if let Some(c) = cmd {
            run(&mut d, &c);
            d.hal_mut().take_tx();
        }
        run(&mut d, &command(4, &[]));
        let tx = d.hal_mut().take_tx();
        assert_eq!(tx.len(), PACKET_LEN);
        assert_eq!(&tx[..3], &[0x55, 4, st]);
    }
}

// frob:ticket 01M9R24Z42Z9T4FGF5BY1Z7K4R
// frob:tests crates/sadi-fw/src/device.rs::Device.poll
#[test]
fn query_mid_packet_is_deferred_to_the_packet_boundary() {
    let mut d = booted();
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    for _ in 0..10 {
        d.on_tick();
    }
    d.hal_mut().take_tx();
    run(&mut d, &command(4, &[]));
    assert!(
        d.hal().tx.is_empty(),
        "no bytes injected inside a data packet"
    );
    for _ in 0..40 {
        d.on_tick();
    }
    let tx = d.hal_mut().take_tx();
    assert_eq!(tx.len(), 40 * 12 + 4 + PACKET_LEN);
    assert_eq!(&tx[tx.len() - PACKET_LEN..][..3], &[0x55, 4, 3]);
}

#[test]
fn repeated_start_reruns_the_adc_sequence() {
    let mut d = booted();
    run(&mut d, &command(1, &[1, 1, 1, 1]));
    for _ in 0..5 {
        d.on_tick();
    }
    d.hal_mut().events.clear();
    run(&mut d, &command(1, &[2, 2, 2, 2]));
    let resets = d
        .hal()
        .events
        .iter()
        .filter(|e| **e == Ev::AdcCommand(0x8500))
        .count();
    assert_eq!(resets, 1);
    assert!(d.hal().events.contains(&Ev::AdcRegister(5, 2)));
}

#[test]
fn bad_tail_and_unknown_opcodes_are_ignored() {
    let mut d = booted();
    let mut bad = command(1, &[1, 1, 1, 1]);
    bad[61] = 0;
    run(&mut d, &bad);
    assert_eq!(d.state(), 1);
    for op in [0u8, 5, 0x94, 0xF4, 0xFF] {
        run(&mut d, &command(op, &[]));
    }
    assert_eq!(d.state(), 1);
    assert!(d.hal().tx.is_empty());
    assert!(d
        .hal()
        .events
        .iter()
        .all(|e| *e == Ev::TimerStop || *e == Ev::Led(false)));
}

#[test]
fn leading_junk_and_split_delivery_are_tolerated() {
    let mut d = booted();
    let mut s = vec![0, 1, 2, 0xAA, 0x13];
    s.extend(command(4, &[]));
    d.hal_mut().send(&s[..30]);
    d.poll();
    assert!(d.hal().tx.is_empty());
    d.hal_mut().send(&s[30..]);
    d.poll();
    assert_eq!(d.hal().tx.len(), PACKET_LEN);
}

#[test]
fn command_overlapping_a_false_start_is_recovered() {
    // A stray 0x55 followed by fewer than 61 bytes, then a real command: the
    // rescan on tail mismatch must find the real frame.
    let mut p = CommandParser::new();
    let mut stream = vec![0x55, 9, 9, 9];
    stream.extend(command(2, &[]));
    let got: Vec<Command> = stream.iter().filter_map(|&b| p.push(b)).collect();
    assert_eq!(got, vec![Command::Stop]);
}

#[test]
fn back_to_back_commands_both_execute() {
    let mut d = booted();
    let mut s = command(1, &[1, 1, 1, 1]);
    s.extend(command(2, &[]));
    run(&mut d, &s);
    assert_eq!(d.state(), 2);
    assert_eq!(d.hal().tx.len(), PACKET_LEN);
}

proptest! {
    #[test]
    fn junk_without_sync_never_hides_a_command(junk in proptest::collection::vec(any::<u8>().prop_filter("no sync", |b| *b != 0x55), 0..200), op in 1u8..=4) {
        let mut p = CommandParser::new();
        let mut s = junk;
        s.extend(command(op, &[3, 3, 3, 3]));
        let got: Vec<Command> = s.iter().filter_map(|&b| p.push(b)).collect();
        prop_assert_eq!(got.len(), 1);
    }

    #[test]
    fn arbitrary_bytes_never_panic_and_buffer_is_bounded(bytes in proptest::collection::vec(any::<u8>(), 0..2000)) {
        let mut p = CommandParser::new();
        for b in bytes {
            let _ = p.push(b);
            prop_assert!(p.pending() < sadi_fw::COMMAND_LEN);
        }
    }
}

// frob:ticket 01M9TS72QQB9SW9564CMW9RRV6
// frob:tests crates/sadi-fw/src/rx.rs::CommandParser.push
// frob:tests crates/sadi-fw/src/rx.rs::CommandParser.pending
#[test]
fn pending_counts_an_unfinished_frame() {
    let mut p = CommandParser::new();
    assert_eq!(p.pending(), 0);
    for &b in &command(1, &[])[..3] {
        assert!(p.push(b).is_none());
    }
    assert_eq!(p.pending(), 3);
}

// frob:ticket 01M9TS72QQB9SW9564CMW9RRV6
// frob:tests crates/sadi-fw/src/ads8688.rs::write_register_frame
#[test]
fn write_register_frame_packs_address_write_bit_and_value() {
    use sadi_fw::ads8688::{write_register_frame, REG_RANGE_CH0};
    assert_eq!(write_register_frame(REG_RANGE_CH0, 1), 0x0B01);
}
