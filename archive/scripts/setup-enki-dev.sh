#!/bin/bash
# enki-dev distrobox bootstrap
# Run: distrobox enter enki-dev -- bash scripts/setup-enki-dev.sh
set -euo pipefail

echo "=== enki-dev bootstrap ==="

# System packages
sudo pacman -Syu --noconfirm \
  base-devel rust cargo clang cmake pkg-config git openssl

# Set rustup default
rustup default stable

# Verify
echo "=== verifying ==="
rustc --version
cargo --version
clang --version | head -1
cmake --version | head -1
echo "=== bootstrap complete ==="
echo ""
echo "Usage:"
echo "  distrobox enter enki-dev"
echo "  cd ~/projects/personal/ENKI"
echo "  cargo build"
echo "  cargo test"
