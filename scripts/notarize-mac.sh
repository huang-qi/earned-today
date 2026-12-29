#!/bin/sh
# Submit only a reviewed Developer ID build. Keep the input archive unchanged.
set -eu
if test "$#" -ne 2; then
    echo "用法  scripts/notarize-mac.sh 已签名的ZIP 钥匙串配置名" >&2
    exit 2
fi
archive=$1
dest="${archive%.zip}-notarized.zip"
test ! -e "$dest" || { echo "目标文件已存在" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
ditto -x -k "$archive" "$work"
app="$work/工位爆金币 Beta.app"
codesign --verify --deep --strict "$app"
codesign -dv "$app" 2>&1 | grep -q '^Authority=Developer ID Application:' || {
    echo "需要先用 Developer ID Application 签名，未提交。" >&2
    exit 1
}
xcrun notarytool submit "$archive" --keychain-profile "$2" --wait
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute -vv "$app"
ditto -c -k --keepParent "$app" "$dest"
shasum -a 256 "$dest"
