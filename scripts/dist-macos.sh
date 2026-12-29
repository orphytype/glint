#!/usr/bin/env bash
# Builds macOS download(s) into dist/:
#   Glint-<version>-macos.dmg         universal binary (default)
#   Glint-<version>-macos-arm64.dmg   when MACOS_TARGETS=aarch64-apple-darwin
#   Glint-<version>-macos-x86_64.dmg  when MACOS_TARGETS=x86_64-apple-darwin
#
#   scripts/dist-macos.sh              build and package
#   NO_BUILD=1 scripts/dist-macos.sh   package the binaries already in target/<arch>/release
#
# Runs on macOS (needs lipo, iconutil, codesign and hdiutil).
# The app is signed ad hoc, not with a Developer ID, so the first launch goes through
# right-click -> Open (or System Settings -> Privacy & Security -> Open Anyway).
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)

version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -1)
dist="$root/dist"
mkdir -p "$dist"

if [ -n "${MACOS_TARGETS:-}" ]; then
    read -r -a targets <<< "$MACOS_TARGETS"
else
    targets=(aarch64-apple-darwin x86_64-apple-darwin)
fi

if [ -z "${NO_BUILD:-}" ]; then
    # Without RUNE's headless tools, which only the developer scenes use.
    MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release --locked -p glint --bin glint --no-default-features $(for t in "${targets[@]}"; do echo "--target $t"; done)
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/Glint.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

# Strip each arch slice; merge with lipo only when packaging more than one arch.
for t in "${targets[@]}"; do
    strip -x "target/$t/release/glint"
done
if [ "${#targets[@]}" -eq 1 ]; then
    cp "target/${targets[0]}/release/glint" "$app/Contents/MacOS/glint"
else
    lipo -create -output "$app/Contents/MacOS/glint" $(for t in "${targets[@]}"; do echo "target/$t/release/glint"; done)
fi

sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
iconutil -c icns packaging/macos/glint.iconset -o "$app/Contents/Resources/glint.icns"
cp LICENSE NOTICE.md "$app/Contents/Resources/"

# Ad hoc: enough for Apple silicon to run it, and it seals the bundle.
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

# The disk image: the app beside a link to Applications.
stage="$work/dmg"
mkdir -p "$stage"
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"

dmg_name="${MACOS_DMG_NAME:-Glint-$version-macos.dmg}"
out="$dist/$dmg_name"
# Retry DMG creation: Spotlight or XProtect on macOS CI runners can briefly hold
# the staging folder and trigger `hdiutil: create failed - Resource busy`.
for attempt in 1 2 3 4 5; do
    rm -f "$out"
    if hdiutil create -volname "Glint $version" -srcfolder "$stage" -fs HFS+ -format ULMO -ov "$out"; then
        break
    fi
    if [ "$attempt" -eq 5 ]; then
        exit 1
    fi
    sleep 4
done

ls -la "$dist"
