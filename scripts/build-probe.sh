#!/usr/bin/env bash
set -euo pipefail

target=armv7-unknown-linux-musleabihf
binary=target/$target/release/paperdrop-probe
cargo build --locked --release --target "$target" --target-dir target --package paperdrop-probe

header=$(LC_ALL=C llvm-readelf -h "$binary")
program_headers=$(LC_ALL=C llvm-readelf -l "$binary")
dynamic=$(LC_ALL=C llvm-readelf -d "$binary")
flags=$(awk '/Flags:/ { sub(/,$/, "", $2); print $2 }' <<< "$header")

if ! grep -Eq 'Class:[[:space:]]+ELF32$' <<< "$header" ||
   ! grep -Eq 'Data:.*little endian$' <<< "$header" ||
   ! grep -Eq 'Machine:[[:space:]]+ARM$' <<< "$header" ||
   ! grep -Eq 'Type:[[:space:]]+(EXEC|DYN)([[:space:]]|$)' <<< "$header" ||
   [[ ! $flags =~ ^0[xX][[:xdigit:]]+$ ]] ||
   (( (flags & 0xFF000600) != 0x05000400 )) ||
   grep -Eq '^[[:space:]]*INTERP[[:space:]]' <<< "$program_headers" ||
   grep -Fq '(NEEDED)' <<< "$dynamic"; then
    printf 'Expected a static little-endian ARM ELF32 EABI5 hard-float executable: %s\n' "$binary" >&2
    exit 1
fi

file "$binary"
