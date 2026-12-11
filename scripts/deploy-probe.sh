#!/bin/sh
set -eu

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ] || [ -z "$1" ]; then
    echo "Usage: sh scripts/deploy-probe.sh <trusted-ssh-destination> [binary]" >&2
    exit 2
fi
case "$1" in
    -*) echo "Use an SSH host or alias as the destination" >&2; exit 2 ;;
esac

binary=${2:-target/armv7-unknown-linux-musleabihf/release/paperdrop-probe}
if [ ! -f "$binary" ] || [ ! -s "$binary" ]; then
    printf 'Missing or empty probe binary: %s\n' "$binary" >&2
    exit 1
fi
if command -v sha256sum >/dev/null 2>&1; then
    digest=$(sha256sum < "$binary")
else
    digest=$(shasum -a 256 < "$binary")
fi
digest=${digest%% *}
case "$digest" in
    ''|*[!0123456789abcdef]*) echo "Invalid local SHA-256 digest" >&2; exit 1 ;;
esac
[ "${#digest}" = 64 ] || exit 1

remote_script=$(cat <<'REMOTE'
set -eu
base=/mnt/us/paperdrop-probe
destination=$base/paperdrop-probe-$expected

if [ ! -d /mnt/us ] || [ -L "$base" ] || [ -L "$destination" ] || [ -d "$destination" ]; then
    echo "Unsafe probe destination or missing Kindle user storage" >&2
    exit 1
fi
user_storage=$(readlink -f /mnt/us)
if ! awk -v location="$user_storage" '
    $2 == location && $4 ~ /(^|,)rw(,|$)/ && $4 !~ /(^|,)noexec(,|$)/ { usable = 1 }
    END { exit !usable }
' /proc/mounts; then
    echo "Kindle user storage must be mounted read-write and allow execution" >&2
    exit 1
fi
umask 077
mkdir -p "$base"
temp=$(mktemp "$base/.paperdrop-probe.XXXXXX")
trap 'rm -f "$temp"' EXIT
trap 'exit 1' HUP INT TERM
cat > "$temp"
if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum < "$temp")
else
    actual=$(busybox sha256sum < "$temp")
fi
if [ "${actual%% *}" != "$expected" ]; then
    echo "Kindle SHA-256 differs from the local binary" >&2
    exit 1
fi
chmod 755 "$temp"
mv -f "$temp" "$destination"
printf '%s\n' "$destination"
REMOTE
)

# Expand the verified digest and fixed program on the host. The remote shell reads the binary on stdin.
# shellcheck disable=SC2029
ssh -T -o BatchMode=yes -o StrictHostKeyChecking=yes -o ClearAllForwardings=yes \
    -o ConnectTimeout=5 -- "$1" "expected=$digest
$remote_script" < "$binary"
