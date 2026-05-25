# Codex

> Hand gesture control as primary input - bringing humans closer to machines.

## The Vision

Current computing forces humans to adapt to machines. We memorize keyboard shortcuts, contort our hands around layered menus, and translate intent through plastic keyboards. **Codex** inverts this relationship.

Hand gestures become the default input medium. The keyboard becomes a rare fallback for developers and power users. Computing feels natural - like moving your actual hands.

## What It Does

Codex captures hand tracking via webcam, processes landmarks through MediaPipe, and injects synthetic mouse/keyboard events directly into the operating system. The result feels like your hands are controlling the cursor - because they are.

## Key Features

- **Ultra-low latency** - Target sub-50ms pipeline optimized for ARM (RPi 3B)
- **Gesture-to-input pipeline** - Hand positions directly mapped to cursor
- **Modular providers** - Swap camera/vision/input backends without changing core
- **OS-agnostic injection** - Works with any application (not VR-specific)
- **Scale-independent** - 1:1 for large CAD models, zoomable for precision work

## Target Use Cases

1. **CAD in Mixed Reality** - 1:1 gesture control for designing cars, buildings, products
2. **Accessibility** - Alternative input for those who cannot use traditional keyboards
3. **Presentations** - Natural gesturing without memorizing shortcuts
4. **Tabletop computing** - Hands-as-input for portable setups

## Architecture

```
Webcam → Camera Provider → Vision Provider (MediaPipe) → Ring Buffer 
                                                         ↓
                                              Orchestrator (gesture mapping)
                                                         ↓
                                              Input Provider (uinput) → OS
```

## Getting Started

```bash
# Build
./build.sh

# Test camera capture
./codex --capture-only

# Run with debug window
./codex --debug-show
```

## Configuration

Environment variables:

```
ENKI_CAMERA_PROVIDER=v4l2     # or libcamera, mock
ENKI_CAMERA_WIDTH=640         # capture resolution
ENKI_CAMERA_FPS=30            # target fps
ENKI_CURSOR_SENSITIVITY=10    # movement multiplier
ENKI_SMOOTHING_FACTOR=0.3     # EMA weight (lower = smoother)
ENKI_IDLE_TIMEOUT=30          # seconds before idle action
ENKI_CLICK_DEBOUNCE_MS=300    # click cooldown
```

## Status

Pre-alpha. Pipeline exists. Detection pending benchmark on ARM hardware.

## Why ARM (RPi 3B)?

The Pi 3B constraint forces optimization from day one. If it works on 1GB RAM ARMv8, it works anywhere. This isn't about the Pi specifically - it's about proving the pipeline can be lightweight enough for any device.

## Contributing

This is a personal project. Ideas and feedback welcome.

## License

TBD