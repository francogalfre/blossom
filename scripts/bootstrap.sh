#!/bin/sh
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

rustup toolchain install

for formula in xcodegen periphery; do
  command -v "$formula" >/dev/null 2>&1 || brew install "$formula"
done

command -v cargo-machete >/dev/null 2>&1 || cargo install cargo-machete --locked

bunx lefthook install
