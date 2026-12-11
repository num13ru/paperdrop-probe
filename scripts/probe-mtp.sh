#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 2 || ! $2 =~ ^(0x[[:xdigit:]]+|[0-9]+)$ || ! $1 =~ ^(install|fetch)$ ]]; then
    echo "Usage: bash scripts/probe-mtp.sh <install|fetch> <Kindle USB location>" >&2
    exit 2
fi

location=$2
repo_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
extension=/extensions/paperdrop-probe
data=/paperdrop-probe

mtp() {
    local action=$1
    shift
    mtp-rs "$action" --location "$location" "$@"
}

install() {
    local bundle=$repo_dir/kindle-extension/paperdrop-probe
    local binary=$repo_dir/target/armv7-unknown-linux-musleabihf/release/paperdrop-probe
    if [[ ! -s $binary ]]; then
        echo "Build the ARMv7 Kindle binary first." >&2
        exit 1
    fi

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
    mtp put "$bundle/config.xml" "$extension/config.xml" --verify
    mtp put "$bundle/menu.json" "$extension/menu.json" --verify
    echo "Unplug USB, then select PaperDrop Probe → Run read-only checks in KUAL."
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

"$1"
