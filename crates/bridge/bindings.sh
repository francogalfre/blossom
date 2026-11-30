#!/bin/sh
set -eu

cd "$(dirname "$0")"

cargo build --package blossom-bridge

rm -rf generated/swift generated/headers
mkdir -p generated/swift generated/headers

cargo run --package blossom-bridge --bin bindgen -- generate \
  --library ../../target/debug/libblossom_bridge.a \
  --language swift \
  --out-dir generated/swift

mv generated/swift/*.h generated/headers/
mv generated/swift/*.modulemap generated/headers/module.modulemap
