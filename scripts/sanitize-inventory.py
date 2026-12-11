"""Remove common device and network identifiers from the inventory stream."""

import ipaddress
import re
import sys


MAC = re.compile(r"(?<!\w)(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}(?!\w)", re.I)
IPV4 = re.compile(r"(?<![\w.])(?:\d{1,3}\.){3}\d{1,3}(?![\w.])")
IPV6 = re.compile(r"[0-9a-f.]*:[0-9a-f.:]+(?:%[\w.-]+)?", re.I)
PRIVATE_FIELD = re.compile(
    r"^\s*(?:serial(?:[ _-]?number)?|ssid|mesh(?:\s+id|id)|alias|altname)(?:\s*[:=]|\s+)",
    re.I,
)
BUILD_HOST = re.compile(r"\([^()\s]+@[^()\s]+\)")
NETWORK_SECTIONS = {"ip link", "ip addr", "ip route", "ip -6 addr", "ip -6 route", "iw dev"}
KERNEL_OPTIONS = re.compile(
    r"^(?:# )?CONFIG_(?:ARM|AEABI|VFP|NEON|MODULES|COMPAT|CFG80211|MAC80211|WLAN|"
    r"WIRELESS|WEXT|MT76|MTK|BT|TUN|IPV6|PACKET|NL80211|NETLINK|MMC|USB|FW_LOADER)(?:[_= ]|$)"
)


def redact_ipv6(match):
    try:
        ipaddress.IPv6Address(match.group())
    except ValueError:
        return match.group()
    return "[IPv6]"


def sanitize(lines):
    section = ""
    for line in lines:
        line = line.rstrip("\n")
        if line.startswith("### "):
            section = line[4:]
        elif PRIVATE_FIELD.match(line):
            yield "[identifier redacted]"
            continue
        elif section == "Kernel configuration":
            if not (line.startswith("[") or KERNEL_OPTIONS.match(line)):
                continue
        elif section == "uname -a" and line.startswith("Linux "):
            line = re.sub(r"^(Linux) \S+", r"\1 [hostname]", line)
        line = BUILD_HOST.sub("([build user and host])", line)
        if section in NETWORK_SECTIONS:
            line = IPV6.sub(redact_ipv6, line)
            line = IPV4.sub("[IPv4]", line)
        line = MAC.sub("[MAC]", line)
        yield line


if __name__ == "__main__":
    for record in sanitize(sys.stdin):
        print(record)
