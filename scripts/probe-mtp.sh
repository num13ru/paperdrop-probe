#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 2 || ! $2 =~ ^(0x[[:xdigit:]]+|[0-9]+)$ || ! $1 =~ ^(install|fetch|install_monitor|fetch_monitor)$ ]]; then
    echo "Usage: bash scripts/probe-mtp.sh <install|fetch|install_monitor|fetch_monitor> <Kindle USB location>" >&2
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
    mtp put "$bundle/config.xml" "$extension/config.xml" --verify
    mtp put "$bundle/menu.json" "$extension/menu.json" --verify
    echo "Unplug USB, then select PaperDrop Probe → Run read-only checks in KUAL."
}

install_monitor() {
    require_binary
    mtp ls "$extension/bin" >/dev/null
    mtp put "$binary" "$extension/bin/paperdrop-probe-monitor" --replace --verify
    mtp put "$bundle/bin/monitor.sh" "$extension/bin/monitor.sh" --replace --verify
    mtp put "$bundle/menu.json" "$extension/menu.json" --replace --verify
    echo "PaperDrop Probe → Test temporary monitor interface is ready in KUAL."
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

"$1"
