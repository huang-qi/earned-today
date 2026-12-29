#!/bin/sh
# Rebuild the macOS icon after editing the SVG. Packaging uses the checked-in ICNS.
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d "${TMPDIR:-/tmp}/earned-icon.XXXXXX")
setdir="$work/Coin.iconset"
mkdir "$setdir"
for pts in 16 32 128 256 512; do
    for scale in 1 2; do
        suffix=""
        if [ "$scale" = 2 ]; then suffix="@2x"; fi
        size=$((pts * scale))
        # Choose artwork by physical pixel count, including Retina slots.
        case "$size" in
            16|32) source="assets/icon/coin-$size.svg" ;;
            *) source="assets/icon/coin.svg" ;;
        esac
        rsvg-convert -w "$size" -h "$size" "$source" \
            -o "$setdir/icon_${pts}x${pts}${suffix}.png"
    done
done
iconutil -c icns "$setdir" -o "$work/Coin.icns"
mv "$work/Coin.icns" assets/Coin.icns
rm "$setdir"/*.png
rmdir "$setdir" "$work"
