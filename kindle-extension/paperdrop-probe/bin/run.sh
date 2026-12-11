#!/bin/sh
set -eu
export LC_ALL=C
umask 077

bin_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
base=/mnt/us/paperdrop-probe
[ ! -L "$base" ]
mkdir -p "$base"
run_dir=$(mktemp -d "$base/run.XXXXXX")

inventory_exit=0
sh "$bin_dir/target-inventory.sh" > "$run_dir/inventory.raw" 2>&1 || inventory_exit=$?

probe_exit=0
(
    binary=$bin_dir/paperdrop-probe
    if [ ! -x "$binary" ]; then
        chmod +x "$binary" || exit
    fi
    exec "$binary" report
) > "$run_dir/report.json" 2> "$run_dir/probe-error.txt" || probe_exit=$?

printf 'inventory_exit=%s\nprobe_exit=%s\n' "$inventory_exit" "$probe_exit" > "$run_dir/status.txt"
marker=$(mktemp "$base/.latest.XXXXXX")
trap 'rm -f "$marker"' EXIT
trap 'exit 1' HUP INT TERM
printf '%s\n' "${run_dir##*/}" > "$marker"
mv -f "$marker" "$base/latest-run.txt"
