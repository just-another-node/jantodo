#!/usr/bin/env bash
set -euo pipefail

if (( $# != 3)); then
    printf 'Usage: bash %s MASTER.png [OUTPUT_DIR] [TEMP_DIR]\n' "$0" >&2
    exit 1
fi

source_png=$1
output_dir=$2
temp_dir=$3

printf 'TODO: ANDROID ICONS\n'