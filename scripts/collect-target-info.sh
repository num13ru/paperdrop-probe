#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 || -z $1 || $1 == -* ]]; then
    echo "Usage: bash scripts/collect-target-info.sh <trusted-ssh-destination>" >&2
    exit 2
fi

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ssh -T -o BatchMode=yes -o StrictHostKeyChecking=yes -o ClearAllForwardings=yes \
    -o ConnectTimeout=5 -- "$1" 'LC_ALL=C sh -s' < "$script_dir/target-inventory.sh" \
    | python3 "$script_dir/sanitize-inventory.py"
