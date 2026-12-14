//! Cross-check: the firmware core against the sadi-proto reference codec.
#![forbid(unsafe_code)]

mod common;

use common::FakeBoard;
use sadi_fw::{Device, RawSample};
use sadi_proto::codec::{AdcRange, Command, Decoder, DeviceState, Packet};

fn exchange(d: &mut Device<FakeBoard>, cmd: &Command) {
    d.hal_mut().send(&cmd.encode());
    d.poll();
}

// frob:ticket 01M9R24ZDTNX43BJ1ZBRPNC53E
// frob:tests crates/sadi-fw/src/device.rs::Device.poll
#[test]
fn reference_decoder_reads_a_full_session() {
    let mut d = Device::new(FakeBoard::default());
    d.hal_mut().din = 0xA5;
    for i in 0..300 {
        d.hal_mut().samples.push_back(RawSample {
            encoder: i - 100,
            adc: [i as u16, 0xFFFF - i as u16, 0x8000, 7],
        });
    }
    let mut dec = Decoder::new();

    d.boot();
    exchange(&mut d, &Command::Query);
    let ranges = [AdcRange::from_code(1).unwrap(); 4];
    exchange(&mut d, &Command::Start { ranges });
    for _ in 0..150 {
        d.on_tick();
    }
    exchange(&mut d, &Command::Stop);
    dec.push(&d.hal_mut().take_tx());

    let pkts: Vec<Packet> = dec
        .drain()
        .into_iter()
        .map(|r| r.expect("clean stream"))
        .collect();
    let versions = pkts
        .iter()
        .filter(|p| matches!(p, Packet::Version(_)))
        .count();
    let datas: Vec<_> = pkts
        .iter()
        .filter_map(|p| {
            if let Packet::Data(p) = p {
                Some(p)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(versions, 2, "boot packet and query reply");
    assert_eq!(datas.len(), 3);
    for (i, p) in datas.iter().enumerate() {
        assert_eq!(p.msg_count, i as u32);
        assert_eq!(p.digital_inputs, 0xA5);
        assert_eq!(p.samples.len(), 50);
    }
    assert_eq!(datas[1].samples[0].encoder, 50 - 100);
    assert!(matches!(pkts.last(), Some(Packet::StopAck(_))));
    assert_eq!(pkts.last().unwrap().state(), DeviceState::Stopped);
    assert_eq!(dec.stats().dropped_bytes, 0);
}

// frob:ticket 01M9R24ZDTNX43BJ1ZBRPNC53E
// frob:tests crates/sadi-fw/src/device.rs::Device.on_tick
#[test]
fn truncated_stream_is_resynchronised_by_the_reference_decoder() {
    let mut d = Device::new(FakeBoard::default());
    d.boot();
    let ranges = [AdcRange::from_code(1).unwrap(); 4];
    exchange(&mut d, &Command::Start { ranges });
    for _ in 0..70 {
        d.on_tick();
    }
    exchange(&mut d, &Command::Stop);
    let mut dec = Decoder::new();
    dec.push(&d.hal_mut().take_tx());
    let ok: Vec<Packet> = dec.drain().into_iter().filter_map(Result::ok).collect();
    let kinds: Vec<&str> = ok
        .iter()
        .map(|p| match p {
            Packet::Version(_) => "v",
            Packet::Data(_) => "d",
            Packet::StopAck(_) => "s",
        })
        .collect();
    assert_eq!(kinds, vec!["v", "d", "s"]);
}
