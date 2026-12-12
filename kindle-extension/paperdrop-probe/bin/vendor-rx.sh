#!/bin/sh
set -eu
export LC_ALL=C
umask 077

bin_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
base=/mnt/us/paperdrop-probe
[ ! -L "$base" ]
mkdir -p "$base"
run_dir=$(mktemp -d "$base/vendor-rx.XXXXXX")
binary=$bin_dir/paperdrop-probe-vendor-rx
if [ ! -f "$binary" ]; then
    binary=$bin_dir/paperdrop-probe-driver
fi
if [ ! -f "$binary" ]; then
    binary=$bin_dir/paperdrop-probe
fi

printf 'probe_exit=in_progress\n' > "$run_dir/status.txt"
marker=$(mktemp "$base/.latest-vendor-rx.XXXXXX")
trap 'rm -f "$marker"' EXIT
printf '%s\n' "${run_dir##*/}" > "$marker"
mv -f "$marker" "$base/latest-vendor-rx-run.txt"
trap ':' HUP INT TERM
sync

probe_exit=0
(
    if [ ! -x "$binary" ]; then
        chmod +x "$binary" || exit
    fi
    exec "$binary" wifi vendor-monitor-rx "$run_dir" "$@"
) > "$run_dir/report.json" 2> "$run_dir/runner-error.txt" || probe_exit=$?
printf 'probe_exit=%s\n' "$probe_exit" > "$run_dir/status.txt"
if [ "$probe_exit" = 0 ]; then
    cat "$run_dir/report.json"
else
    cat "$run_dir/runner-error.txt" >&2
fi
printf 'Vendor monitor evidence saved in %s\n' "$run_dir"
exit "$probe_exit"
