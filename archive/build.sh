#!/bin/bash
set -e

echo "[BUILD] Building ENKI..."
cargo build --release

echo "[BUILD] Done — run ./target/release/enki --help"
