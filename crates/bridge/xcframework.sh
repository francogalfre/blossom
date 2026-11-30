#!/bin/sh
set -eu

cd "$(dirname "$0")"

export MACOSX_DEPLOYMENT_TARGET=14.0
library=libblossom_bridge.a

for target in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --package blossom-bridge --lib --release --target "$target"
done

rm -rf generated/universal generated/core.xcframework
mkdir -p generated/universal

lipo -create \
  "../../target/aarch64-apple-darwin/release/$library" \
  "../../target/x86_64-apple-darwin/release/$library" \
  -output "generated/universal/$library"

xcodebuild -create-xcframework \
  -library "generated/universal/$library" \
  -headers generated/headers \
  -output generated/core.xcframework
