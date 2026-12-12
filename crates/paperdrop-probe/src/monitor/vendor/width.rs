/// Read the live interface width when available. Otherwise require a matching
/// associated BSS, a matching primary frequency, and explicit HT operation.
pub fn determine(
    info: &str,
    cache: &str,
    bssid: &str,
    frequency: u16,
) -> Option<(u16, &'static str)> {
    if let Some(width) = info.lines().find_map(|line| {
        line.split_once("width: ")?
            .1
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    }) {
        return Some((width, "interface_chandef"));
    }

    // Keep this fallback to the 2.4 and 5 GHz bands the PW6 driver exposes.
    if !matches!(frequency, 2412..=2484 | 5000..=5895) {
        return None;
    }
    let bss = cache.split("\nBSS ").find(|block| {
        let Some(header) = block.lines().next() else {
            return false;
        };
        let address = header
            .strip_prefix("BSS ")
            .unwrap_or(header)
            .split([' ', '('])
            .next();
        address.is_some_and(|address| address.eq_ignore_ascii_case(bssid))
            && header.trim_end().ends_with(" -- associated")
            && block.lines().any(|line| {
                line.trim()
                    .strip_prefix("freq:")
                    .and_then(|value| value.trim().parse::<u16>().ok())
                    == Some(frequency)
            })
    })?;
    let mut section = "";
    let mut ht_no_secondary = false;
    for line in bss.lines().map(str::trim) {
        if line.starts_with("EHT operation") || line.contains("6 GHz operation") {
            return None;
        }
        if !line.starts_with('*') {
            section = line;
            continue;
        }
        if section == "HT operation:"
            && let Some(value) = line.strip_prefix("* secondary channel offset:")
        {
            ht_no_secondary = value.trim() == "no secondary";
        }
    }
    if let Some(vht) = bss
        .lines()
        .map(str::trim)
        .position(|line| line == "VHT operation:")
    {
        let code = bss
            .lines()
            .skip(vht + 1)
            .map(str::trim)
            .take_while(|line| line.starts_with('*'))
            .find_map(|line| {
                line.strip_prefix("* channel width:")?
                    .split_whitespace()
                    .next()?
                    .parse::<u8>()
                    .ok()
            })?;
        if code != 0 {
            return None;
        }
    }
    ht_no_secondary.then_some((20, "associated_bss_operation"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BSSID: &str = "02:03:04:05:06:07";
    const CACHE: &str = "BSS 02:03:04:05:06:07(on wlan0) -- associated\n\tfreq: 5180\n\tHT operation:\n\t\t * secondary channel offset: no secondary\n\tVHT operation:\n\t\t * channel width: 0 (20 or 40 MHz)\n";

    #[test]
    fn requires_positive_width_evidence_for_the_associated_bss() {
        assert_eq!(
            determine("channel 36 (5180 MHz), width: 80 MHz", CACHE, BSSID, 5180),
            Some((80, "interface_chandef"))
        );
        assert_eq!(
            determine("", CACHE, BSSID, 5180),
            Some((20, "associated_bss_operation"))
        );
        assert_eq!(determine("", CACHE, BSSID, 5200), None);
        assert_eq!(determine("", CACHE, "02:03:04:05:06:08", 5180), None);
        assert_eq!(
            determine("", &CACHE.replace(" -- associated", ""), BSSID, 5180),
            None
        );
        assert_eq!(
            determine("", &CACHE.replace("no secondary", "above"), BSSID, 5180),
            None
        );
        assert_eq!(
            determine("", &CACHE.replace("width: 0", "width: 1"), BSSID, 5180),
            None
        );
        assert_eq!(determine("type managed", "", BSSID, 5180), None);
    }
}
