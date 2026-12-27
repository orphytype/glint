#!/usr/bin/env bash
# Builds the Linux downloads into dist/ for the machine architecture (x86_64 or aarch64):
#   Glint-<version>-<arch>.AppImage        runs as is on most distributions
#   glint_<version>-1_<deb-arch>.deb       Debian, Ubuntu, Mint, Pop!_OS...
#   glint-<version>-1.<arch>.rpm           Fedora, openSUSE, RHEL...
#   glint-<version>-linux-<arch>.tar.gz    anything else: unpack and run ./install.sh
#
#   scripts/dist-linux.sh                  all four
#   scripts/dist-linux.sh tar deb          only those (any of: appimage deb rpm tar)
#   NO_BUILD=1 scripts/dist-linux.sh       package the binary already in target/release
#
# Needs: a C compiler, pkg-config, and the ALSA, fontconfig and Wayland headers to build
# (Debian: build-essential pkg-config libasound2-dev libfontconfig1-dev libwayland-dev);
# cargo-deb and cargo-generate-rpm for those two; curl for appimagetool, fetched on first use.
# The AppImage bundles libxkbcommon-x11, so Debian needs libxkbcommon-x11-0 installed.
# Build on the oldest system you want to support: the binary needs that glibc or newer.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)

version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -1)
arch=$(uname -m)
dist="$root/dist"
bin="$root/target/release/glint"
mkdir -p "$dist"

kinds=("$@")
[ ${#kinds[@]} -eq 0 ] && kinds=(appimage deb rpm tar)
want() { local k; for k in "${kinds[@]}"; do [ "$k" = "$1" ] && return 0; done; return 1; }

if [ -z "${NO_BUILD:-}" ]; then
    # Without RUNE's headless tools, which only the developer scenes use.
    cargo build --release --locked -p glint --bin glint --no-default-features
fi
[ -x "$bin" ] || { echo "no $bin; build it first" >&2; exit 1; }

icons() { # $1: the hicolor root to fill
    for s in 256 128 64 48 32; do
        install -Dm644 "packaging/linux/icons/$s.png" "$1/${s}x${s}/apps/glint.png"
    done
}

if want tar; then
    stage="$dist/glint-$version"
    rm -rf "$stage"
    install -Dm755 "$bin" "$stage/glint"
    install -Dm644 packaging/linux/glint.desktop "$stage/glint.desktop"
    install -Dm644 packaging/linux/glint.metainfo.xml "$stage/glint.metainfo.xml"
    icons "$stage/icons"
    install -Dm755 packaging/linux/install.sh "$stage/install.sh"
    install -Dm644 LICENSE "$stage/LICENSE"
    install -Dm644 README.md "$stage/README.md"
    install -Dm644 NOTICE.md "$stage/NOTICE.md"
    GZIP=-9 tar -C "$dist" -czf "$dist/glint-$version-linux-$arch.tar.gz" "glint-$version"
    rm -rf "$stage"
    echo "tar: $dist/glint-$version-linux-$arch.tar.gz"
fi

if want deb; then
    cargo deb -p glint --no-build --no-strip --output "$dist/"
fi

if want rpm; then
    # RPM versions cannot hold a hyphen: 0.1.1-alpha becomes 0.1.0~alpha, which sorts before 0.1.0.
    rpm_version=$(printf '%s' "$version" | sed 's/-/~/g')
    cargo generate-rpm -p crates/glint -o "$dist/" -s "version = \"$rpm_version\""
fi

if want appimage; then
    tool="$root/target/appimagetool-$arch.AppImage"
    if [ ! -x "$tool" ]; then
        curl -fsSL -o "$tool" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$arch.AppImage
        chmod +x "$tool"
    fi
    app="$root/target/Glint.AppDir"
    rm -rf "$app"
    install -Dm755 "$bin" "$app/usr/bin/glint"
    install -Dm644 packaging/linux/glint.desktop "$app/usr/share/applications/glint.desktop"
    install -Dm644 packaging/linux/glint.metainfo.xml "$app/usr/share/metainfo/glint.appdata.xml"
    icons "$app/usr/share/icons/hicolor"
    cp packaging/linux/glint.desktop "$app/glint.desktop"
    cp packaging/linux/icons/256.png "$app/glint.png"
    ln -s glint.png "$app/.DirIcon"
    # winit dlopens libxkbcommon-x11 for the X11 backend, so ldd on the binary
    # never lists it. Bundle it with its dependencies, or the AppImage cannot
    # open a window on systems that do not have them.
    libdir="$app/usr/lib"
    mkdir -p "$libdir"
    for lib in libxkbcommon-x11.so.0 libxkbcommon.so.0 libxcb-xkb.so.1; do
        path=$(find /usr/lib /lib -name "$lib" 2>/dev/null | head -n1)
        [ -n "$path" ] || { echo "missing $lib; install libxkbcommon-x11-0" >&2; exit 1; }
        cp -L "$path" "$libdir/"
    done
    cat > "$app/AppRun" <<'EOF'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
export LD_LIBRARY_PATH="$here/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$here/usr/bin/glint" "$@"
EOF
    chmod +x "$app/AppRun"
    # Without FUSE (a container, CI) the tool unpacks itself instead of mounting.
    ARCH=$arch APPIMAGE_EXTRACT_AND_RUN=1 "$tool" --comp xz --no-appstream "$app" "$dist/Glint-$version-$arch.AppImage"
    rm -rf "$app"
fi

ls -la "$dist"
