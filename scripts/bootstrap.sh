#!/bin/sh
# Installs the tools the repository needs beyond `bun install`. Safe to run again.
set -eu

cd "$(dirname "$0")/.."

require() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "bootstrap: $1 is required ($2)" >&2
    exit 1
  }
}

require rustup "https://rustup.rs"
require brew "https://brew.sh"
require xcodebuild "install Xcode from the App Store"

# Without arguments rustup installs the toolchain pinned in rust-toolchain.toml.
rustup toolchain install

for formula in xcodegen periphery cargo-machete; do
  command -v "$formula" >/dev/null 2>&1 || brew install "$formula"
done

bunx lefthook install
