#!/bin/bash
set -e

mkdir -p build

echo "[BUILD] Building ENKI..."
echo "[BUILD] Configuring CMake..."
cmake -B build -S .

echo "[BUILD] Compiling..."
cmake --build build -j$(nproc)

echo "[BUILD] Done - run ./build/codex --help"
