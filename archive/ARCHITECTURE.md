# ENKI Architecture

## Pipeline

```
┌─────────┐   ┌────────────────────────────┐   ┌───────────┐   ┌──────────────────┐
│ Camera  │──▶│ TFLite Inference Pipeline  │──▶│ Gesture   │──▶│ Output Providers │
│ Provider│   │                            │   │ Classifier│   │                  │
│         │   │  1. Palm detection         │   │           │   │  ├─ uinput       │
│ v4l2 /  │   │  2. Hand landmark          │   │ Pinch     │   │  ├─ Oberon sock  │
│ libcam  │   │  3. ROI crop               │   │ Point     │   │  └─ stdout       │
└─────────┘   └────────────────────────────┘   │ Swipe     │   └──────────────────┘
                                               │ Grab      │
                                               │ ...       │
                                               └───────────┘
```

## Modules

### `camera/`
- `CameraProvider` trait — `next_frame() -> Option<Frame>`
- `v4l2::V4l2Camera` — UVC webcams
- `libcamera::LibcameraCamera` — RPi camera module
- `mock::MockCamera` — test double, replays frames

### `ml/`
- `palm_detection` — runs `palm_detection.tflite`, returns `Option<BBox>`
- `hand_landmark` — crops ROI, runs `hand_landmark.tflite`, returns `Landmarks`
- `pipeline` — orchestrates: frame → palm → landmark → `Landmarks`
- `tflite` — minimal unsafe FFI wrapper over `libtensorflowlite_c.so`

### `gesture/`
- `Gesture` enum — `Pinch { strength, pos }`, `Point { dir, pos }`, `Swipe(Direction)`, `Grab { strength }`, `Tap`, `Spread`, `Peace`, `Fist`, `None`
- `classify` — pure functions, no state, no deps. Input: `Landmarks`, Output: `Vec<Gesture>`

Stateful tracking (e.g. pinch→drag) lives in a thin `GestureTracker` that holds last `N` frames.

### `output/`
- `OutputProvider` trait — `emit(landmarks, gestures)`
- `uinput::UinputSink` — synthetic mouse events / button clicks
- `oberon::OberonSink` — Unix domain socket, pushes serialized frame + gestures
- `stdout::StdoutSink` — JSON lines for debugging / other OS integration

### `protocol/`
Shared types used in the Oberon socket protocol:
```rust
struct Frame {
    timestamp: u64,
    hands: Vec<Hand>,
    gestures: Vec<Gesture>,
}

struct Hand {
    landmarks: [Vec3; 21],
    handedness: f32, // 0.0 = right, 1.0 = left
}
```

Bincode-serialized, length-delimited over Unix seqpacket socket.

## Threading

```
Camera thread ──→ Frame ──→ ML thread ──→ Landmarks ──→ Gesture thread ──→ Output threads
                              │                              │
                         bounded channel              broadcast channel
```

3+ worker threads, all communication via crossbeam/mpsc channels. No locks in hot path.

## Error handling

```rust
type Result<T> = std::result::Result<T, Error>;

enum Error {
    CameraInit(String),
    Inference(String),
    Output(String),
}
```

Propagate up, log, recover or exit. Watchdog thread monitors heartbeats from each stage.

## Configuration

```
ENKI_CAMERA_DEVICE=/dev/video0
ENKI_CAMERA_WIDTH=640
ENKI_CAMERA_HEIGHT=480
ENKI_CAMERA_FPS=30
ENKI_MODEL_PATH=/usr/share/enki/models/
ENKI_OBERON_SOCKET=/run/enki/oberon.sock
ENKI_SMOOTHING=0.3
```
