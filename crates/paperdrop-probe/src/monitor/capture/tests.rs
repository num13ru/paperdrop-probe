use super::coverage::Coverage;
use super::frame::{Frame, Mac, ParseError, subtype_name};
use super::{Radiotap, parse_transmitters};

const RECEIVER: Mac = [0x02, 0, 0, 0, 0, 1];
const MAC: Mac = [0x02, 0, 0, 0, 0, 2];
const AP: Mac = [0x02, 0, 0, 0, 0, 3];
const OTHER: Mac = [0x02, 0, 0, 0, 0, 4];
const RADIOTAP: [u8; 8] = [0, 0, 8, 0, 0, 0, 0, 0];

fn header(kind: u8, subtype: u8, flags: u8, length: usize, transmitter: Mac) -> Vec<u8> {
    let mut bytes = vec![0; length];
    bytes[0] = (subtype << 4) | (kind << 2);
    bytes[1] = flags;
    bytes[4..10].copy_from_slice(&RECEIVER);
    if length >= 16 {
        bytes[10..16].copy_from_slice(&transmitter);
    }
    if kind != 1 && length >= 24 {
        bytes[16..22].copy_from_slice(&AP);
    }
    if length >= 30 && flags & 3 == 3 {
        bytes[24..30].copy_from_slice(&OTHER);
    }
    bytes
}

#[test]
fn management_subtypes_keep_receiver_transmitter_and_bssid_distinct() {
    for (subtype, name) in [
        (0, "association_request"),
        (1, "association_response"),
        (4, "probe_request"),
        (5, "probe_response"),
        (8, "beacon"),
        (11, "authentication"),
        (13, "action"),
        (15, "other_management"),
    ] {
        let frame = Frame::parse(&header(0, subtype, 0, 24, MAC)).unwrap();
        assert_eq!(subtype_name(frame.kind, frame.subtype), name);
        assert_eq!(frame.transmitter, Some(MAC));
        assert_eq!(frame.destination, Some(RECEIVER));
        assert_eq!(frame.bssid, Some(AP));
    }
    assert_eq!(
        Frame::parse(&header(0, 8, 1, 24, AP)).err(),
        Some(ParseError::Malformed)
    );
}

#[test]
fn data_addresses_follow_ds_bits_and_qos_and_order_extend_headers() {
    for (flags, length, source, destination, bssid) in [
        (0, 26, MAC, RECEIVER, Some(AP)),
        (1, 26, MAC, AP, Some(RECEIVER)),
        (2, 26, AP, RECEIVER, Some(MAC)),
        (3, 32, OTHER, AP, None),
    ] {
        let bytes = header(2, 8, flags | 0xc0, length + 4, MAC);
        let frame = Frame::parse(&bytes).unwrap();
        assert_eq!(frame.header_len, length + 4);
        assert_eq!(frame.transmitter, Some(MAC));
        assert_eq!(frame.source, Some(source));
        assert_eq!(frame.destination, Some(destination));
        assert_eq!(frame.bssid, bssid);
        assert!(frame.protected && frame.payload_capable());
        assert_eq!(
            Frame::parse(&bytes[..bytes.len() - 1]).err(),
            Some(ParseError::Truncated)
        );
    }
    for (subtype, length, payload_capable) in [(0, 24, true), (4, 24, false), (12, 26, false)] {
        let frame = Frame::parse(&header(2, subtype, 0, length, MAC)).unwrap();
        assert_eq!(frame.payload_capable(), payload_capable);
    }
    assert_eq!(
        Frame::parse(&header(2, 13, 0, 26, MAC)).err(),
        Some(ParseError::Unsupported)
    );
}

#[test]
fn control_lengths_and_transmitter_availability_vary_by_subtype() {
    for (subtype, length, transmitter) in [
        (8, 20, Some(MAC)),
        (9, 148, Some(MAC)),
        (11, 16, Some(MAC)),
        (12, 10, None),
        (13, 10, None),
        (14, 16, None),
    ] {
        let bytes = header(1, subtype, 0, length, MAC);
        assert_eq!(
            Frame::parse(&bytes).unwrap().usable_transmitter(),
            transmitter
        );
        assert_eq!(
            Frame::parse(&bytes[..length - 1]).err(),
            Some(ParseError::Truncated)
        );
    }
    let mut compressed_block_ack = header(1, 9, 0, 28, MAC);
    compressed_block_ack[16] = 4;
    assert_eq!(Frame::parse(&compressed_block_ack).unwrap().header_len, 28);
    assert_eq!(
        Frame::parse(&header(1, 6, 0, 16, MAC)).err(),
        Some(ParseError::Unsupported)
    );
}

#[test]
fn radiotap_alignment_flags_and_fcs_do_not_inflate_body_bytes() {
    let mut bytes = vec![0; 31];
    bytes[2] = 31;
    bytes[4..8].copy_from_slice(&0x8000_002b_u32.to_le_bytes());
    bytes[16..24].copy_from_slice(&1234_u64.to_le_bytes());
    bytes[24] = 0x30;
    bytes[26..28].copy_from_slice(&2437_u16.to_le_bytes());
    bytes[30] = (-61_i8) as u8;
    bytes.extend(header(2, 8, 0x40, 32, MAC)); // 26-byte header, 2 padding, 4 FCS.
    let radio = Radiotap::parse(&bytes).unwrap();
    assert_eq!(radio.tsft, Some(1234));
    assert_eq!(radio.frequency_mhz, Some(2437));
    assert_eq!(radio.signal_dbm, Some(-61));
    let packet = radio.packet(&bytes, bytes.len()).unwrap();
    assert!(!packet.body_bytes_present);
    assert!(packet.frame.protected && packet.frame.payload_capable());
    let truncated = &bytes[..31 + 24];
    assert_eq!(
        radio.packet(truncated, bytes.len()).err(),
        Some(ParseError::Truncated)
    );
    let mut invalid = RADIOTAP;
    invalid[4] = 1;
    assert_eq!(Radiotap::parse(&invalid).err(), Some(ParseError::Malformed));
    assert_eq!(
        Radiotap::parse(&bytes[..30]).err(),
        Some(ParseError::Truncated)
    );
}

#[test]
fn coverage_counts_before_filtering_and_only_samples_owned_subtypes() {
    let transmitters = [MAC, AP];
    let mut coverage = Coverage::new(&transmitters);
    for (kind, subtype, length, transmitter) in [
        (0, 8, 24, AP),
        (2, 0, 30, MAC),
        (2, 4, 24, OTHER),
        (1, 13, 10, OTHER),
    ] {
        let bytes = [
            RADIOTAP.to_vec(),
            header(kind, subtype, 0, length, transmitter),
        ]
        .concat();
        for elapsed in 0..6 {
            coverage.record(&bytes, bytes.len(), elapsed);
        }
    }
    let unsupported = [RADIOTAP.as_slice(), &[0x0f, 0]].concat();
    let truncated = [RADIOTAP.as_slice(), &[0, 0]].concat();
    let malformed = [RADIOTAP.as_slice(), &[0, 1]].concat();
    coverage.record(&unsupported, unsupported.len(), 7);
    coverage.record(&truncated, truncated.len(), 8);
    coverage.record(&malformed, malformed.len(), 9);
    coverage.record(&RADIOTAP[..7], RADIOTAP.len(), 10);
    let summary = coverage.summary();
    let rx = &summary["rx"];
    for (key, count) in [
        ("socket_packets", 28),
        ("valid_radiotap", 27),
        ("invalid_radiotap", 1),
        ("valid_dot11", 24),
        ("unsupported_dot11", 1),
        ("malformed_dot11", 1),
        ("truncated_dot11", 1),
        ("truncated_packets", 2),
        ("socket_buffer_truncated", 1),
        ("ownership_matched", 12),
        ("ownership_unmatched", 6),
        ("without_usable_transmitter", 6),
    ] {
        assert_eq!(rx[key], count, "{key}");
    }
    assert_eq!(summary["frames"]["frame_types"]["control"], 6);
    assert_eq!(summary["frames"]["payload_capable_with_body_bytes"], 6);
    let owned = summary["owned_transmitters"].as_array().unwrap();
    assert_eq!(owned.len(), 2);
    for (row, name) in owned.iter().zip(["data", "beacon"]) {
        let samples = row["representative_samples"].as_array().unwrap();
        assert_eq!(samples.len(), 4);
        assert!(samples.iter().all(|sample| sample["subtype_name"] == name));
    }
    assert!(!summary.to_string().contains("02:00:00:00:00:"));
}

#[test]
fn owned_transmitter_lists_keep_legacy_single_address_and_reject_invalid_entries() {
    assert_eq!(parse_transmitters("02:00:00:00:00:02").unwrap(), [MAC]);
    assert_eq!(
        parse_transmitters("02:00:00:00:00:02,02:00:00:00:00:03").unwrap(),
        [MAC, AP]
    );
    for input in [
        "",
        "02:00:00:00:00:02,",
        "02:00:00:00:00:02,02:00:00:00:00:02",
        "ff:ff:ff:ff:ff:ff",
        "02:00:00:00:00:01,02:00:00:00:00:02,02:00:00:00:00:03,02:00:00:00:00:04",
    ] {
        assert!(parse_transmitters(input).is_err(), "{input}");
    }
}
