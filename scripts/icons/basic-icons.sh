#!/usr/bin/env bash
set -euo pipefail

if (( ! $# == 3)); then
    printf 'Usage: bash %s MASTER.png [OUTPUT_DIR] [TEMP_DIR]\n' "$0" >&2
    exit 1
fi

source_png=$1
output_dir=$2
temp_dir=$3

iconset="$temp_dir/icon.iconset"
mkdir "$iconset"

for size in 16 32 128 256 512; do 
    retina_size=$((size * 2))
    sips -z "$size" "$size" "$source_png" --out "$iconset/icon_${size}x${size}.png" > /dev/null
    sips -z "$retina_size" "$retina_size" "$source_png" --out "$iconset/icon_${size}x${size}@2x.png" > /dev/null
done
iconutil -c icns "$iconset" -o "$temp_dir/icon.icns"

magick "$source_png" -resize 256x256 "PNG32:$temp_dir/icon.png"
magick "$temp_dir/icon.png" -define icon:auto-resize=256,128,64,48,32,16 "$temp_dir/icon.ico"
magick "$temp_dir/icon.png" -define icon:auto-resize=48,32,16 "$temp_dir/favicon.ico"

mkdir -p -- "$output_dir"
for name in icon.icns icon.ico favicon.ico icon.png; do
    cp -- "$temp_dir/$name" "$output_dir/$name"
    printf 'Wrote %s/%s\n' "$output_dir" "$name"
done