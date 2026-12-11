#!/bin/sh
set -eu
export LC_ALL=C
umask 077

bin_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
base=/mnt/us/paperdrop-probe
[ ! -L "$base" ]
mkdir -p "$base"
run_dir=$(mktemp -d "$base/monitor.XXXXXX")
binary=$bin_dir/paperdrop-probe-monitor
if [ ! -f "$binary" ]; then
    binary=$bin_dir/paperdrop-probe
fi

probe_exit=0
(
    if [ ! -x "$binary" ]; then
        chmod +x "$binary" || exit
    fi
    exec "$binary" wifi monitor-test "$run_dir" "$@"
) > "$run_dir/report.json" 2> "$run_dir/monitor-error.txt" || probe_exit=$?

printf 'probe_exit=%s\n' "$probe_exit" > "$run_dir/status.txt"
marker=$(mktemp "$base/.latest-monitor.XXXXXX")
trap 'rm -f "$marker"' EXIT
trap 'exit 1' HUP INT TERM
printf '%s\n' "${run_dir##*/}" > "$marker"
mv -f "$marker" "$base/latest-monitor-run.txt"
printf 'Monitor test report saved to %s\n' "$run_dir"
