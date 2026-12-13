//! Firmware behaviour driven by docs/protocol-vectors.json (set v1_003_mom).
#![forbid(unsafe_code)]

mod common;

use common::{named, unhex, vectors, FakeBoard};
use sadi_fw::{Command, CommandParser, Device, RawSample, PACKET_LEN, SAMPLE_RATE_HZ};

fn parse_all(bytes: &[u8]) -> Vec<Command> {
    let mut p = CommandParser::new();
    bytes.iter().filter_map(|&b| p.push(b)).collect()
}

// frob:ticket 01M9R24YTM1YQ5XBPG7YGSN0GJ
// frob:tests crates/sadi-fw/src/rx.rs::CommandParser.push
#[test]
fn host_command_vectors_parse() {
    let v = vectors();
    for e in v["host_to_device"].as_array().unwrap() {
        let cmds = parse_all(&unhex(e["bytes"].as_str().unwrap()));
        assert_eq!(cmds.len(), 1, "{}", e["name"]);
        let want = e["decoded"]["cmd"].as_u64().unwrap();
        match cmds[0] {
            Command::Start { ranges } => {
                assert_eq!(want, 1);
                let r: Vec<u8> = e["decoded"]["adc_ranges"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_u64().unwrap() as u8)
                    .collect();
                assert_eq!(ranges.to_vec(), r);
            }
            Command::Stop => assert_eq!(want, 2),
            Command::Reset => assert_eq!(want, 3),
            Command::Query => assert_eq!(want, 4),
        }
    }
}

// frob:ticket 01M9R24YTM1YQ5XBPG7YGSN0GJ
// frob:tests crates/sadi-fw/src/tx.rs::write_version
// frob:tests crates/sadi-fw/src/device.rs::Device.boot
#[test]
fn boot_packet_matches_vector() {
    let v = vectors();
    let want = unhex(
        named(
            &v["device_to_host"],
            "boot_or_query_reply_fw_1_003_state_booted",
        )["bytes"]
            .as_str()
            .unwrap(),
    );
    let mut d = Device::new(FakeBoard::default());
    d.boot();
    assert_eq!(d.hal_mut().take_tx(), want);
    assert_eq!(d.hal().flushes, 1, "SIWU pulsed after the packet");
}

// frob:ticket 01M9R24YTM1YQ5XBPG7YGSN0GJ
// frob:tests crates/sadi-fw/src/tx.rs::write_version
#[test]
fn query_reply_while_running_matches_vector() {
    let v = vectors();
    let want = unhex(
        named(&v["device_to_host"], "query_reply_while_running")["bytes"]
            .as_str()
            .unwrap(),
    );
    let mut d = Device::new(FakeBoard::default());
    d.boot();
    d.hal_mut().send(&common::command(1, &[1, 1, 1, 1]));
    d.poll();
    d.hal_mut().take_tx();
    d.hal_mut().send(&common::command(4, &[]));
    d.poll();
    assert_eq!(d.hal_mut().take_tx(), want);
}

// frob:ticket 01M9R24YTM1YQ5XBPG7YGSN0GJ
// frob:tests crates/sadi-fw/src/tx.rs::write_stop_ack
#[test]
fn stop_ack_matches_vector() {
    let v = vectors();
    let want = unhex(
        named(&v["device_to_host"], "stop_ack")["bytes"]
            .as_str()
            .unwrap(),
    );
    let mut d = Device::new(FakeBoard::default());
    d.boot();
    d.hal_mut().take_tx();
    d.hal_mut().send(&common::command(2, &[]));
    d.poll();
    assert_eq!(d.hal_mut().take_tx(), want);
}

// frob:ticket 01M9R24Z42Z9T4FGF5BY1Z7K4R
// frob:tests crates/sadi-fw/src/tx.rs::DataStream.tick
#[test]
fn data_packets_match_vectors() {
    let v = vectors();
    for name in ["data_packet_ranges_1_1_1_1", "data_packet_ranges_0_5_11_15"] {
        let e = named(&v["device_to_host"], name);
        let want = unhex(e["bytes"].as_str().unwrap());
        let dec = &e["decoded"];
        let ranges: Vec<u8> = e["adc_ranges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_u64().unwrap() as u8)
            .collect();

        let mut board = FakeBoard {
            din: dec["digital_inputs"].as_u64().unwrap() as u8,
            ..FakeBoard::default()
        };
        for s in dec["samples"].as_array().unwrap() {
            let raw: Vec<u16> = s["adc_raw"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u16)
                .collect();
            board.samples.push_back(RawSample {
                encoder: s["encoder"].as_i64().unwrap() as i32,
                adc: [raw[0], raw[1], raw[2], raw[3]],
            });
        }
        let mut d = Device::new(board);
        d.boot();
        let mut start = vec![0u8; 0];
        start.extend(&ranges);
        d.hal_mut().send(&common::command(1, &start));
        d.poll();
        d.hal_mut().take_tx();
        d.set_msg_count(dec["msg_count"].as_u64().unwrap() as u32);
        for _ in 0..50 {
            d.on_tick();
        }
        let got = d.hal_mut().take_tx();
        assert_eq!(got.len(), PACKET_LEN, "{name}");
        assert_eq!(got, want, "{name}");
        assert_eq!(d.msg_count(), dec["msg_count"].as_u64().unwrap() as u32 + 1);
    }
}

// frob:ticket 01M9R24YTM1YQ5XBPG7YGSN0GJ
// frob:tests crates/sadi-fw/src/rx.rs::CommandParser.push
#[test]
fn invalid_range_codes_are_passed_through_verbatim() {
    // The original writes the payload bytes straight into the ADC registers.
    let v = vectors();
    for c in v["invalid_range_codes"].as_array().unwrap() {
        let code = c.as_u64().unwrap() as u8;
        let cmds = parse_all(&common::command(1, &[code, 0, 0, 0]));
        assert_eq!(
            cmds,
            vec![Command::Start {
                ranges: [code, 0, 0, 0]
            }]
        );
    }
}

#[test]
fn constants_match_vectors() {
    let v = vectors();
    let c = &v["constants"];
    assert_eq!(c["command_length"], sadi_fw::COMMAND_LEN);
    assert_eq!(c["packet_length"], sadi_fw::PACKET_LEN);
    assert_eq!(c["sync_byte"], sadi_fw::SYNC);
    assert_eq!(c["samples_per_packet"], sadi_fw::SAMPLES_PER_PACKET);
    assert_eq!(c["sample_rate_hz"], SAMPLE_RATE_HZ);
    assert_eq!(c["packets_per_second"], SAMPLE_RATE_HZ / 50);
    assert_eq!(unhex(c["tail"].as_str().unwrap()), sadi_fw::TAIL);
    assert_eq!(c["cmd_codes"]["start"], 1);
    assert_eq!(c["device_states"]["booted"], sadi_fw::state::BOOTED);
    assert_eq!(c["device_states"]["stopped"], sadi_fw::state::STOPPED);
    assert_eq!(c["device_states"]["running"], sadi_fw::state::RUNNING);
    assert_eq!(c["reply_types"]["data"], sadi_fw::ptype::DATA);
    assert_eq!(c["reply_types"]["version_or_boot"], sadi_fw::ptype::VERSION);
    assert_eq!(c["reply_types"]["stop_ack"], sadi_fw::ptype::STOP_ACK);
}
