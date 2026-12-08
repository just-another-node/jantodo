#!/usr/bin/env bash
set -euo pipefail

if (( $# < 1 || $# > 2)); then
    printf 'Usage: bash %s MASTER.png [OUTPUT_DIR]\n' "$0" >&2
    exit 1
fi

temp_dir=$(mktemp -d)
trap 'rm -rf -- "$temp_dir"' EXIT
cp -- "$1" "$temp_dir/input.png"
source_png="$temp_dir/input.png"
output_dir=${2:-assets/app-icons}
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)

for tool in magick sips iconutil; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        printf 'Missing required tool: %s\n' "$tool" >&2
        exit 1
    fi
done

if [[ ! -f "$source_png" ]]; then
    printf 'Master PNG not found: %s\n' "$source_png" >&2
    exit 1
fi

[[ "$source_png" = /* ]] || source_png="$PWD/$source_png"
dimensions=$(magick identify -ping -format '%m %w %h\n' "$source_png")
if [[ ! "$dimensions" =~ ^PNG\ ([0-9]+)\ ([0-9]+)$ ]]; then
    printf 'Use a single square PNG as the master image.\n' >&2
    exit 1
fi
width=${BASH_REMATCH[1]}
height=${BASH_REMATCH[2]}
if (( width != height || width < 1024)); then
    printf 'The master PNG must be square and at least 1024 x 1024 pixels.\n' >&2
    exit 1
fi

bash "$script_dir/icons/basic-icons.sh" "$source_png" "$output_dir" "$temp_dir"
bash "$script_dir/icons/ios-icons.sh" "$source_png" "$output_dir" "$temp_dir"
bash "$script_dir/icons/android-icons.sh" "$source_png" "$output_dir" "$temp_dir"