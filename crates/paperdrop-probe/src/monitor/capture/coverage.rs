use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::frame::{Mac, ParseError, subtype_name};
use super::{Packet, Radiotap};

const SAMPLES_PER_SUBTYPE: usize = 4;
const TIMING_SAMPLE_LIMIT: usize = 64;

#[derive(Default)]
struct MetadataCounts {
    tsft: u64,
    rssi: u64,
    channel: u64,
    bad_fcs: u64,
}

impl MetadataCounts {
    fn record(&mut self, radio: Radiotap) {
        self.tsft += u64::from(radio.tsft.is_some());
        self.rssi += u64::from(radio.signal_dbm.is_some());
        self.channel += u64::from(radio.frequency_mhz.is_some());
        self.bad_fcs += u64::from(radio.flags & 0x40 != 0);
    }

    fn summary(&self) -> Value {
        json!({"tsft_present": self.tsft, "rssi_present": self.rssi,
            "channel_present": self.channel, "bad_fcs_reported": self.bad_fcs})
    }
}

#[derive(Default)]
struct FrameCounts {
    by_type: [u64; 3],
    by_subtype: BTreeMap<(u8, u8), u64>,
    protected: u64,
    payload_capable: u64,
    payload_capable_with_body: u64,
}

impl FrameCounts {
    fn record(&mut self, packet: &Packet) {
        let frame = packet.frame;
        self.by_type[usize::from(frame.kind)] += 1;
        *self
            .by_subtype
            .entry((frame.kind, frame.subtype))
            .or_default() += 1;
        self.protected += u64::from(frame.protected);
        self.payload_capable += u64::from(frame.payload_capable());
        self.payload_capable_with_body +=
            u64::from(frame.payload_capable() && packet.body_bytes_present);
    }

    fn summary(&self) -> Value {
        let subtypes: Vec<_> = self
            .by_subtype
            .iter()
            .map(|(&(kind, subtype), &count)| {
                json!({"frame_type": kind, "frame_subtype": subtype,
                "name": subtype_name(kind, subtype), "count": count})
            })
            .collect();
        json!({"frame_types": {"management": self.by_type[0], "control": self.by_type[1], "data": self.by_type[2]},
            "frame_subtypes": subtypes, "protected_frames": self.protected,
            "payload_capable_subtype": self.payload_capable,
            "payload_capable_with_body_bytes": self.payload_capable_with_body})
    }
}

#[derive(Default)]
struct OwnedCounts {
    frames: FrameCounts,
    metadata: MetadataCounts,
    samples: BTreeMap<(u8, u8), Vec<Value>>,
}

pub(crate) struct Coverage<'a> {
    transmitters: &'a [Mac],
    owned: Vec<OwnedCounts>,
    frames: FrameCounts,
    metadata: MetadataCounts,
    timing: Vec<(u32, u128)>,
    socket_packets: u64,
    valid_radiotap: u64,
    invalid_radiotap: u64,
    valid_dot11: u64,
    unsupported_dot11: u64,
    malformed_dot11: u64,
    truncated_dot11: u64,
    truncated_packets: u64,
    socket_buffer_truncated: u64,
    matched: u64,
    unmatched: u64,
    without_transmitter: u64,
}

impl<'a> Coverage<'a> {
    pub fn new(transmitters: &'a [Mac]) -> Self {
        Self {
            transmitters,
            owned: transmitters
                .iter()
                .map(|_| OwnedCounts::default())
                .collect(),
            frames: FrameCounts::default(),
            metadata: MetadataCounts::default(),
            timing: Vec::new(),
            socket_packets: 0,
            valid_radiotap: 0,
            invalid_radiotap: 0,
            valid_dot11: 0,
            unsupported_dot11: 0,
            malformed_dot11: 0,
            truncated_dot11: 0,
            truncated_packets: 0,
            socket_buffer_truncated: 0,
            matched: 0,
            unmatched: 0,
            without_transmitter: 0,
        }
    }

    pub fn record(&mut self, bytes: &[u8], wire_length: usize, elapsed_us: u128) {
        self.socket_packets += 1;
        let buffer_truncated = wire_length > bytes.len();
        self.socket_buffer_truncated += u64::from(buffer_truncated);
        let radio = match Radiotap::parse(bytes) {
            Ok(radio) => radio,
            Err(error) => {
                self.invalid_radiotap += 1;
                self.truncated_packets +=
                    u64::from(buffer_truncated || error == ParseError::Truncated);
                return;
            }
        };
        self.valid_radiotap += 1;
        self.metadata.record(radio);
        let packet = match radio.packet(bytes, wire_length) {
            Ok(packet) => packet,
            Err(error) => {
                match error {
                    ParseError::Truncated => self.truncated_dot11 += 1,
                    ParseError::Malformed => self.malformed_dot11 += 1,
                    ParseError::Unsupported => self.unsupported_dot11 += 1,
                }
                self.truncated_packets +=
                    u64::from(buffer_truncated || error == ParseError::Truncated);
                return;
            }
        };
        self.truncated_packets += u64::from(buffer_truncated);
        self.valid_dot11 += 1;
        self.frames.record(&packet);
        let Some(transmitter) = packet.frame.usable_transmitter() else {
            self.without_transmitter += 1;
            return;
        };
        let Some(index) = self
            .transmitters
            .iter()
            .position(|address| *address == transmitter)
        else {
            self.unmatched += 1;
            return;
        };
        self.matched += 1;
        let owned = &mut self.owned[index];
        owned.frames.record(&packet);
        owned.metadata.record(radio);
        if self.timing.len() < TIMING_SAMPLE_LIMIT
            && let Some(tsft) = radio.tsft.and_then(|tsft| u32::try_from(tsft).ok())
        {
            self.timing.push((tsft, elapsed_us));
        }
        let samples = owned
            .samples
            .entry((packet.frame.kind, packet.frame.subtype))
            .or_default();
        if samples.len() < SAMPLES_PER_SUBTYPE {
            let mut sample = packet.sample();
            sample["elapsed_us"] = json!(elapsed_us);
            samples.push(sample);
        }
    }

    pub fn summary(&self) -> Value {
        // Use the configured argument order to identify owned sources in artifacts.
        let owned: Vec<_> = self
            .owned
            .iter()
            .enumerate()
            .map(|(index, counts)| {
                let samples: Vec<_> = counts.samples.values().flatten().collect();
                json!({"slot": index + 1, "frames": counts.frames.summary(),
                "metadata": counts.metadata.summary(), "representative_samples": samples})
            })
            .collect();
        let timing_pairs: Vec<_> = self
            .timing
            .windows(2)
            .map(|pair| {
                let delta = pair[1].0.wrapping_sub(pair[0].0);
                json!({"tsft_delta_mod_u32": delta, "host_delta_us": pair[1].1 - pair[0].1})
            })
            .collect();
        let nonzero_deltas = self
            .timing
            .windows(2)
            .filter(|pair| pair[0].0 != pair[1].0)
            .count();
        json!({
            "rx": {"socket_packets": self.socket_packets, "valid_radiotap": self.valid_radiotap,
                "invalid_radiotap": self.invalid_radiotap, "valid_dot11": self.valid_dot11,
                "unsupported_dot11": self.unsupported_dot11, "malformed_dot11": self.malformed_dot11,
                "truncated_dot11": self.truncated_dot11, "truncated_packets": self.truncated_packets,
                "socket_buffer_truncated": self.socket_buffer_truncated,
                "ownership_matched": self.matched, "ownership_unmatched": self.unmatched,
                "without_usable_transmitter": self.without_transmitter},
            "frames": self.frames.summary(), "metadata": self.metadata.summary(),
            "owned_transmitters": owned, "timing_samples": self.timing.len(),
            "nonzero_tsft_deltas": nonzero_deltas, "timing_pairs": timing_pairs,
        })
    }
}
