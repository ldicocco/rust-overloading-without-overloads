#!/bin/sh
# Check the crate in every configuration that its README promises.
# Usage: ./check.sh [lint|test|bare|msrv|nightly|package]...   (default: all)
set -eu
cd "$(dirname "$0")"

MSRV=1.85.0
# A Cortex-M0: no std, no heap by default, and no atomic compare-and-swap.
TARGET=thumbv6m-none-eabi

toolchain() {
    rustup run "$1" rustc --version >/dev/null 2>&1 || {
        echo "missing: rustup toolchain install $1 --profile minimal" >&2
        exit 1
    }
}

# ANCHOR: steps
lint() {
    cargo fmt --all --check
    RUSTFLAGS="-D warnings" cargo check --workspace --all-targets
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace
}

test() {
    for features in "" alloc macros alloc,macros; do
        echo "--- features: ${features:-none}"
        cargo test --quiet --no-default-features --features "$features"
    done
    cargo test --quiet -p tupled-macros
}

bare() {
    cargo build -p bare-metal --target "$TARGET"
    for features in "" alloc alloc,macros; do
        cargo build --lib --no-default-features --features "$features" --target "$TARGET"
    done
}

msrv() {
    toolchain "$MSRV"
    cargo "+$MSRV" test --quiet
}

nightly() {
    toolchain nightly
    cargo +nightly test --quiet --all-features
    RUSTDOCFLAGS="--cfg docsrs -D warnings" cargo +nightly doc --no-deps --all-features
}

package() {
    cargo publish --workspace --dry-run --allow-dirty
}
# ANCHOR_END: steps

for step in ${*:-lint test bare msrv nightly package}; do
    echo "== $step"
    "$step"
done
echo "ok"
