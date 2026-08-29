# ENKI Porting Tracker

C++ → Rust migration. C++ is the specification. Behavioral parity first, elegance later.

Reference commit: `c322d2a` (initial C++ source)

## Behavior Checklist (Orchestrator)

- [ ] Frame timing: 30fps target (33333μs per frame)
- [ ] Idle timeout: 30s of no hands → release input
- [ ] Cursor smoothing: exponential moving average, factor 0.3
- [ ] Cursor scaling: sensitivity 10, multiplied by 100
- [ ] Two-hand click: index + middle finger confidence > 0.5
- [ ] Click debounce: 300ms between clicks
- [ ] State tracking: smooth_x/y, last_x/y, tracking_initialized
- [ ] Idle counter: increments each frame with no hands, resets on hands

## Active V2 Status

The active root crate currently provides hand-skeleton data types and vector
geometry only. The orchestrator and mock pipeline listed below belong to the
archived V1 workspace and are not part of the active build.

| Subsystem          | C++ | Active Rust | Status      |
| ------------------ | --- | ----------- | ----------- |
| Hand data model    | ✅  | ✅          | In progress |
| Orchestrator       | ✅  | ⏳          | Planned     |
| V4L2 camera        | ✅  | ⏳          | Planned     |
| ML pipeline        | ✅  | ⏳          | Planned     |
| Gesture classifier | ✅  | ⏳          | Planned     |
| uinput output      | ✅  | ⏳          | Planned     |
| Oberon socket      | ❌  | ⏳          | Planned     |
| Config system      | ✅  | ⏳          | Planned     |
