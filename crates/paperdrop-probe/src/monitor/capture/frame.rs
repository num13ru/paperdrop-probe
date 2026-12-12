pub(super) type Mac = [u8; 6];

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ParseError {
    Truncated,
    Malformed,
    Unsupported,
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub kind: u8,
    pub subtype: u8,
    pub header_len: usize,
    pub protected: bool,
    pub to_ds: bool,
    pub from_ds: bool,
    pub transmitter: Option<Mac>,
    pub receiver: Mac,
    pub source: Option<Mac>,
    pub destination: Option<Mac>,
    pub bssid: Option<Mac>,
}

impl Frame {
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        let control = bytes.get(..2).ok_or(ParseError::Truncated)?;
        if control[0] & 3 != 0 {
            return Err(ParseError::Unsupported);
        }
        let kind = (control[0] >> 2) & 3;
        let subtype = control[0] >> 4;
        let to_ds = control[1] & 1 != 0;
        let from_ds = control[1] & 2 != 0;
        let protected = control[1] & 0x40 != 0;
        let order = control[1] & 0x80 != 0;
        let qos = kind == 2 && subtype & 8 != 0;
        let header_len = match kind {
            0 if to_ds || from_ds => return Err(ParseError::Malformed),
            0 => 24 + 4 * usize::from(order),
            1 => control_len(subtype, bytes)?,
            2 if subtype == 13 => return Err(ParseError::Unsupported),
            2 => {
                24 + 6 * usize::from(to_ds && from_ds)
                    + 2 * usize::from(qos)
                    + 4 * usize::from(qos && order)
            }
            _ => return Err(ParseError::Unsupported),
        };
        let header = bytes.get(..header_len).ok_or(ParseError::Truncated)?;
        let address = |offset| {
            header
                .get(offset..offset + 6)
                .and_then(|bytes| bytes.try_into().ok())
        };
        let receiver = address(4).ok_or(ParseError::Truncated)?;
        let (transmitter, source, destination, bssid) = match (kind, to_ds, from_ds) {
            (0 | 2, false, false) => (address(10), address(10), Some(receiver), address(16)),
            (2, true, false) => (address(10), address(10), address(16), Some(receiver)),
            (2, false, true) => (address(10), address(16), Some(receiver), address(10)),
            (2, true, true) => (address(10), address(24), address(16), None),
            (1, _, _) => match subtype {
                8 | 9 | 11 => (address(10), None, None, None),
                10 => (address(10), None, None, Some(receiver)),
                14 | 15 => (None, None, None, address(10)),
                _ => (None, None, None, None),
            },
            _ => unreachable!("frame kind and direction were validated above"),
        };
        Ok(Self {
            kind,
            subtype,
            header_len,
            protected,
            to_ds,
            from_ds,
            transmitter,
            receiver,
            source,
            destination,
            bssid,
        })
    }

    pub fn usable_transmitter(self) -> Option<Mac> {
        self.transmitter
            .filter(|address| address[0] & 1 == 0 && *address != [0; 6])
    }

    pub fn payload_capable(self) -> bool {
        self.kind == 2 && matches!(self.subtype, 0..=3 | 8..=11)
    }
}

fn control_len(subtype: u8, bytes: &[u8]) -> Result<usize, ParseError> {
    match subtype {
        7 | 10 | 11 | 14 | 15 => Ok(16),
        12 | 13 => Ok(10),
        8 | 9 => {
            let control = bytes.get(16..18).ok_or(ParseError::Truncated)?;
            let control = u16::from_le_bytes([control[0], control[1]]);
            let variant = (control >> 1) & 0x0f;
            let tid_count = usize::from(control >> 12) + 1;
            match (subtype, variant) {
                (8, 0 | 2) => Ok(20),
                (8, 3) => Ok(18 + 4 * tid_count),
                (9, 0) => Ok(148),
                (9, 2) => {
                    let sequence = *bytes.get(18).ok_or(ParseError::Truncated)?;
                    match sequence & 0x0f {
                        0 => Ok(28),
                        4 => Ok(52),
                        _ => Err(ParseError::Unsupported),
                    }
                }
                (9, 3) => Ok(18 + 12 * tid_count),
                _ => Err(ParseError::Unsupported),
            }
        }
        _ => Err(ParseError::Unsupported),
    }
}

pub(super) fn subtype_name(kind: u8, subtype: u8) -> &'static str {
    match (kind, subtype) {
        (0, 0) => "association_request",
        (0, 1) => "association_response",
        (0, 2) => "reassociation_request",
        (0, 3) => "reassociation_response",
        (0, 4) => "probe_request",
        (0, 5) => "probe_response",
        (0, 8) => "beacon",
        (0, 9) => "atim",
        (0, 10) => "disassociation",
        (0, 11) => "authentication",
        (0, 12) => "deauthentication",
        (0, 13) => "action",
        (0, 14) => "action_no_ack",
        (1, 7) => "control_wrapper",
        (1, 8) => "block_ack_request",
        (1, 9) => "block_ack",
        (1, 10) => "ps_poll",
        (1, 11) => "rts",
        (1, 12) => "cts",
        (1, 13) => "ack",
        (1, 14) => "cf_end",
        (1, 15) => "cf_end_cf_ack",
        (2, 0) => "data",
        (2, 4) => "null_data",
        (2, 8) => "qos_data",
        (2, 12) => "qos_null",
        (0, _) => "other_management",
        (1, _) => "other_control",
        (2, _) => "other_data",
        _ => "unsupported",
    }
}
