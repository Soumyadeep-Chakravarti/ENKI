# ENKI

> Hand gesture control as primary input.

## Architecture

```text
Camera → TFLite (palm + hand_landmark) → landmarks → Gesture enum → uinput + Oberon socket
```

Rust. No OpenCV. No MediaPipe. One heavy dep: `libtensorflowlite_c.so`.

## Build

```bash
cargo build --release          # native
cargo build --release --target aarch64-unknown-linux-gnu   # cross for ARM
```

## Runtime

```bash
RUST_LOG=info enki
```

## Output channels

- **uinput** — injects mouse events for legacy apps
- **Oberon socket** — `/run/enki/oberon.sock` — full 3D landmarks + Gesture events
- **stdout** — JSON lines for testing / standalone use

## Dependencies

| Crate                | Purpose                |
| -------------------- | ---------------------- |
| `v4l2` / `libcamera` | Camera capture         |
| `tflite` (C FFI)     | ML inference           |
| `uinput`             | Legacy input injection |
| `serde` + `bincode`  | Oberon protocol        |
| `tracing`            | Logging                |
| `clap`               | CLI args               |

## Target

Any Linux with a camera. ARM aarch64 preferred (Pi 4/5, Orange Pi).
Pi 3B+ works with `libcamera` and reduced resolution (320×240).

## Status

Pre-alpha. Rust rewrite in progress.
