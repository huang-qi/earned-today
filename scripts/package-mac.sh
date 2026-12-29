#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
out="${1:-dist}"
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
bundle="$out/工位爆金币 Beta.app"
archive="$out/工位爆金币-$version-mac-$(uname -m).zip"
base="$bundle/Contents"
if test -e "$bundle" || test -e "$archive"; then
    echo "目标已存在，请用空目录打包。" >&2
    exit 1
fi
CARGO_BUILD_JOBS=1 cargo build --locked --release
mkdir -p "$base/MacOS" "$base/Frameworks" "$base/Resources"
exe="$base/MacOS/earned-today"
cp target/release/earned-today "$exe"
sdl=$(otool -L "$exe" | awk '/libSDL3.*dylib/{print $1; exit}')
lib="$base/Frameworks/libSDL3.0.dylib"
cp "$(pkg-config --variable=libdir sdl3)/libSDL3.0.dylib" "$lib"
chmod u+w "$lib"
install_name_tool -id '@rpath/libSDL3.0.dylib' "$lib"
install_name_tool -change "$sdl" '@executable_path/../Frameworks/libSDL3.0.dylib' "$exe"
cp assets/Coin.icns resources/OFL.txt resources/SDL-LICENSE.txt LICENSE ASSETS.md THIRD-PARTY-NOTICES.txt "$base/Resources/"
cp resources/album/pond/finishes/fonts/*-OFL.txt "$base/Resources/"
cat > "$base/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "https://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>earned-today</string>
<key>CFBundleIdentifier</key><string>org.earnedtoday.desktop.beta</string>
<key>CFBundleName</key><string>工位爆金币 Beta</string>
<key>CFBundleDisplayName</key><string>工位爆金币 Beta</string>
<key>CFBundleIconFile</key><string>Coin.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>27</string>
<key>CFBundleShortVersionString</key><string>${version%%-*}</string>
<key>CFBundleGetInfoString</key><string>工位爆金币 $version</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
if test -n "${EARNED_SIGN_ID:-}"; then
    codesign --force --timestamp --options runtime --sign "$EARNED_SIGN_ID" "$lib"
    codesign --force --timestamp --options runtime --sign "$EARNED_SIGN_ID" "$bundle"
    codesign -dv "$bundle" 2>&1 | grep -q '^Authority=Developer ID Application:' || {
        echo "签名身份须为 Developer ID Application。" >&2
        exit 1
    }
else
    echo "本地测试包使用临时签名，公开分发前请完成签名和公证。" >&2
    codesign -fs - "$lib"
    codesign -fs - "$bundle"
fi
codesign --verify --strict --deep "$bundle"
ditto -c -k --keepParent --norsrc "$bundle" "$archive"
shasum -a 256 "$archive"
