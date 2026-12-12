#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 2 || ! $2 =~ ^(0x[[:xdigit:]]+|[0-9]+)$ || ! $1 =~ ^(install|fetch|install_monitor|fetch_monitor|install_driver|fetch_driver|install_vendor_rx|fetch_vendor_rx)$ ]]; then
    echo "Usage: bash scripts/probe-mtp.sh <install|fetch|install_monitor|fetch_monitor|install_driver|fetch_driver|install_vendor_rx|fetch_vendor_rx> <Kindle USB location>" >&2
    exit 2
fi

location=$2
repo_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
extension=/extensions/paperdrop-probe
data=/paperdrop-probe
bundle=$repo_dir/kindle-extension/paperdrop-probe
binary=$repo_dir/target/armv7-unknown-linux-musleabihf/release/paperdrop-probe

mtp() {
    local action=$1
    shift
    mtp-rs "$action" --location "$location" "$@"
}

require_binary() {
    if [[ ! -s $binary ]]; then
        echo "Build the ARMv7 Kindle binary first." >&2
        exit 1
    fi

}

install() {
    require_binary
    local existing
    existing=$(mtp ls --json /extensions | python3 -c '
import json, sys
entries = json.load(sys.stdin)["objects"]
print(any(entry["filename"] == "paperdrop-probe" for entry in entries))
')
    if [[ $existing != False ]]; then
        echo "The PaperDrop Probe extension already exists. Inspect it before reinstalling." >&2
        exit 1
    fi

    mtp mkdir "$extension"
    mtp mkdir "$extension/bin"
    mtp put "$binary" "$extension/bin/paperdrop-probe" --verify
    mtp put "$repo_dir/scripts/target-inventory.sh" "$extension/bin/target-inventory.sh" --verify
    mtp put "$bundle/bin/run.sh" "$extension/bin/run.sh" --verify
    mtp put "$bundle/bin/monitor.sh" "$extension/bin/monitor.sh" --verify
    mtp put "$bundle/bin/driver.sh" "$extension/bin/driver.sh" --verify
    mtp put "$bundle/bin/vendor-rx.sh" "$extension/bin/vendor-rx.sh" --verify
    mtp put "$bundle/config.xml" "$extension/config.xml" --verify
    mtp put "$bundle/menu.json" "$extension/menu.json" --verify
    echo "Unplug USB, then select PaperDrop Probe → Run read-only checks in KUAL."
}

install_monitor() {
    require_binary
    mtp ls "$extension/bin" >/dev/null
    mtp put "$binary" "$extension/bin/paperdrop-probe-monitor" --replace --verify
    mtp put "$bundle/bin/monitor.sh" "$extension/bin/monitor.sh" --replace --verify
    install_driver
}

install_driver() {
    require_binary
    mtp ls "$extension/bin" >/dev/null
    mtp put "$binary" "$extension/bin/paperdrop-probe-driver" --replace --verify
    mtp put "$bundle/bin/driver.sh" "$extension/bin/driver.sh" --replace --verify
    publish_vendor_menu
    echo "PaperDrop Probe → Collect wireless driver inventory is ready in KUAL."
}

install_vendor_rx() {
    require_binary
    mtp ls "$extension/bin" >/dev/null
    mtp put "$binary" "$extension/bin/paperdrop-probe-vendor-rx" --replace --verify
    publish_vendor_menu
    echo "PaperDrop Probe → Check vendor monitor prerequisites is ready in KUAL."
}

publish_vendor_menu() {
    mtp put "$bundle/bin/vendor-rx.sh" "$extension/bin/vendor-rx.sh" --replace --verify
    mtp put "$bundle/menu.json" "$extension/menu.json" --replace --verify
}

fetch() {
    local artifacts=$repo_dir/artifacts/hardware
    umask 077
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    mtp get "$data/latest-run.txt" "$scratch/latest-run.txt"
    local run remote destination
    run=$(cat "$scratch/latest-run.txt")
    if [[ ! $run =~ ^run\.[[:alnum:]]{6}$ ]]; then
        echo "Invalid PaperDrop run marker." >&2
        exit 1
    fi
    remote=$data/$run
    destination=$artifacts/$run
    mtp get "$remote/status.txt" "$scratch/status.txt"
    mtp get "$remote/inventory.raw" "$scratch/inventory.raw"
    python3 "$repo_dir/scripts/sanitize-inventory.py" < "$scratch/inventory.raw" > "$scratch/inventory.txt"
    if grep -Fxq 'probe_exit=0' "$scratch/status.txt"; then
        mtp get "$remote/report.json" "$scratch/report.json"
        python3 -c 'import json, sys; json.load(sys.stdin)' < "$scratch/report.json"
    else
        mtp get "$remote/probe-error.txt" "$scratch/probe-error.txt"
    fi

    mkdir "$destination"
    cp "$scratch/status.txt" "$scratch/inventory.txt" "$destination/"
    if [[ -f $scratch/report.json ]]; then
        cp "$scratch/report.json" "$destination/"
    else
        cp "$scratch/probe-error.txt" "$destination/"
    fi
    printf 'Saved evidence in %s\n' "$destination"
    grep -Fxq 'inventory_exit=0' "$destination/status.txt" &&
        grep -Fxq '[collection complete]' "$destination/inventory.txt" &&
        grep -Fxq 'probe_exit=0' "$destination/status.txt"
}

fetch_monitor() {
    local artifacts=$repo_dir/artifacts/hardware
    umask 077
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    mtp get "$data/latest-monitor-run.txt" "$scratch/latest-monitor-run.txt"
    local run remote destination names name
    run=$(cat "$scratch/latest-monitor-run.txt")
    if [[ ! $run =~ ^monitor\.[[:alnum:]]{6}$ ]]; then
        echo "Invalid PaperDrop monitor run marker." >&2
        exit 1
    fi
    remote=$data/$run
    destination=$artifacts/$run
    if [[ -d $destination ]]; then
        printf 'Monitor evidence already saved in %s\n' "$destination"
        return
    fi
    mtp get "$remote/status.txt" "$scratch/status.txt"
    names=$(mtp ls --json "$remote" | python3 -c '
import json, sys
for entry in json.load(sys.stdin)["objects"]:
    print(entry["filename"])
')
    for name in before.raw after.raw create.txt activate.txt delete.txt; do
        if grep -Fxq "$name" <<< "$names"; then
            mtp get "$remote/$name" "$scratch/$name"
            python3 "$repo_dir/scripts/sanitize-inventory.py" < "$scratch/$name" > "$scratch/${name%.*}.sanitized.txt"
        fi
    done
    if grep -Fxq 'probe_exit=0' "$scratch/status.txt"; then
        mtp get "$remote/report.json" "$scratch/report.json"
        python3 -c 'import json, sys; json.load(sys.stdin)' < "$scratch/report.json"
    else
        mtp get "$remote/monitor-error.txt" "$scratch/monitor-error.txt"
    fi
    mkdir "$destination"
    cp "$scratch/status.txt" "$destination/"
    for name in "$scratch"/*.sanitized.txt "$scratch/report.json" "$scratch/monitor-error.txt"; do
        if [[ -f $name ]]; then
            cp "$name" "$destination/"
        fi
    done
    printf 'Saved monitor evidence in %s\n' "$destination"
    grep -Fxq 'probe_exit=0' "$destination/status.txt"
}

fetch_driver() {
    local artifacts=$repo_dir/artifacts/hardware
    umask 077
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    mtp get "$data/latest-driver-run.txt" "$scratch/latest-driver-run.txt"
    local run remote destination module
    run=$(cat "$scratch/latest-driver-run.txt")
    if [[ ! $run =~ ^driver\.[[:alnum:]]{6}$ ]]; then
        echo "Invalid PaperDrop driver run marker." >&2
        exit 1
    fi
    remote=$data/$run
    destination=$artifacts/$run
    if [[ -d $destination ]]; then
        printf 'Driver evidence already saved in %s\n' "$destination"
        grep -Fxq 'probe_exit=0' "$destination/status.txt"
        return
    fi
    mtp get "$remote/status.txt" "$scratch/status.txt"
    if grep -Fxq 'probe_exit=0' "$scratch/status.txt"; then
        mtp get "$remote/report.json" "$scratch/report.json"
        module=$(python3 -c '
import json, sys
artifact = json.load(sys.stdin)["module"]["artifact"]
if artifact["status"] == "copied":
    name = artifact["name"]
    if isinstance(name, dict) and list(name) == ["Unix"]:
        name = bytes(name["Unix"]).decode("ascii")
    if name not in {"wlan_drv_gen4m.ko", "wlan_drv_gen4m.ko.gz", "wlan_drv_gen4m.ko.xz", "wlan_drv_gen4m.ko.zst"}:
        sys.exit("Unexpected driver artifact name")
    print(name)
' < "$scratch/report.json")
        if [[ -n $module ]]; then
            mtp get "$remote/$module" "$scratch/$module"
            python3 -c 'import json, os, sys
size = json.load(sys.stdin)["module"]["artifact"]["bytes"]
if not 0 < size <= 32 * 1024 * 1024 or os.path.getsize(sys.argv[1]) != size:
    sys.exit("Driver artifact size does not match the probe report")' "$scratch/$module" < "$scratch/report.json"
        fi
    else
        mtp get "$remote/driver-error.txt" "$scratch/driver-error.txt"
    fi
    mkdir "$destination"
    cp "$scratch/status.txt" "$destination/"
    if [[ -f $scratch/report.json ]]; then
        cp "$scratch/report.json" "$destination/"
        if [[ -n $module ]]; then
            cp "$scratch/$module" "$destination/"
        fi
    else
        cp "$scratch/driver-error.txt" "$destination/"
    fi
    printf 'Saved driver evidence in %s\n' "$destination"
    grep -Fxq 'probe_exit=0' "$destination/status.txt"
}

fetch_vendor_rx() {
    local artifacts=$repo_dir/artifacts/hardware
    umask 077
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    mtp get "$data/latest-vendor-rx-run.txt" "$scratch/latest-run.txt"
    local run remote destination names name
    run=$(cat "$scratch/latest-run.txt")
    if [[ ! $run =~ ^vendor-rx\.[[:alnum:]]{6}$ ]]; then
        echo "Invalid PaperDrop vendor RX run marker." >&2
        exit 1
    fi
    remote=$data/$run
    destination=$artifacts/$run
    mkdir -p "$destination"
    mtp get "$remote/status.txt" "$scratch/status.txt"
    names=$(mtp ls --json "$remote" | python3 -c 'import json, sys; print("\n".join(entry["filename"] for entry in json.load(sys.stdin)["objects"]))')
    for name in before.raw after.raw; do
        if grep -Fxq "$name" <<< "$names"; then
            mtp get "$remote/$name" "$scratch/$name"
            python3 "$repo_dir/scripts/sanitize-inventory.py" < "$scratch/$name" > "$destination/${name%.*}.sanitized.txt"
        fi
    done
    for name in phase.txt report.json runner-error.txt; do
        if grep -Fxq "$name" <<< "$names"; then
            mtp get "$remote/$name" "$scratch/$name"
            if [[ -s $scratch/$name ]]; then
                cp "$scratch/$name" "$destination/$name"
            fi
        fi
    done
    cp "$scratch/status.txt" "$destination/"
    printf 'Saved vendor RX evidence in %s\n' "$destination"
    grep -Fxq 'probe_exit=0' "$destination/status.txt" && python3 -m json.tool "$destination/report.json" >/dev/null
}

"$1"
