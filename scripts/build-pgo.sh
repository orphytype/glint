#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PGO_DIR="${PGO_DIR:-$ROOT/target/pgo-data}"
NATIVE_ONLY=0
for arg in "$@"; do
    case "$arg" in
        --native-only) NATIVE_ONLY=1 ;;
    esac
done

if [ "$NATIVE_ONLY" -eq 1 ]; then
    RUSTFLAGS="-Ctarget-cpu=native" cargo build --release --bin glint
    echo "Built target/release/glint with -Ctarget-cpu=native"
    exit 0
fi

LLVM_PROFDATA="${LLVM_PROFDATA:-}"
if [ -z "$LLVM_PROFDATA" ]; then
    SYSROOT="$(rustc --print sysroot)"
    CANDIDATE="$(find "$SYSROOT" -name llvm-profdata -type f 2>/dev/null | head -n 1 || true)"
    if [ -n "$CANDIDATE" ]; then
        LLVM_PROFDATA="$CANDIDATE"
    elif command -v llvm-profdata >/dev/null 2>&1; then
        LLVM_PROFDATA="$(command -v llvm-profdata)"
    else
        echo "llvm-profdata not found. Install it via: rustup component add llvm-tools" >&2
        exit 1
    fi
fi

rm -rf "$PGO_DIR"
mkdir -p "$PGO_DIR"

RUSTFLAGS="-Cprofile-generate=$PGO_DIR -Ctarget-cpu=native" cargo build --release --bin glint

echo "Running instrumented binary for profile collection. Interact with Glint (scroll, search, play audio) and close it to continue."
LLVM_PROFILE_FILE="$PGO_DIR/glint-%p-%m.profraw" "$ROOT/target/release/glint" || true

shopt -s nullglob
PROFRAWS=("$PGO_DIR"/*.profraw)
shopt -u nullglob
if [ "${#PROFRAWS[@]}" -eq 0 ]; then
    echo "No .profraw files captured in $PGO_DIR" >&2
    exit 1
fi

"$LLVM_PROFDATA" merge -o "$PGO_DIR/merged.profdata" "${PROFRAWS[@]}"

RUSTFLAGS="-Cprofile-use=$PGO_DIR/merged.profdata -Cllvm-args=-pgo-warn-missing-function -Ctarget-cpu=native" cargo build --release --bin glint

echo "Built PGO + native optimized binary: $ROOT/target/release/glint"
