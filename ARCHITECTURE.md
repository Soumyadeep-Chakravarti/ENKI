# Enki Architecture

## Design Philosophy

1. **Hardware Independence** - Code to interfaces, not implementations
2. **O(1) Hot Path** - IPC never blocks the detection loop
3. **Atomic Modules** - Any provider swappable at runtime via DI

## Provider Architecture (HAL)

### Interfaces

```cpp
// includes/enki/providers/ivision_provider.hpp
class IVisionProvider {
public:
    virtual FramePacket GetFrame() = 0;
    virtual bool Initialize(const Config&) = 0;
    virtual void Shutdown() = 0;
    virtual ~IVisionProvider() = 0;
};
```

### Concrete Implementations

| Provider | Target | Purpose |
|----------|--------|---------|
| `MediaPipeProvider` | Pi 3B | Hand + face landmark detection |
| `MockVisionProvider` | Host | Test doubles for unit testing |
| `LibcameraProvider` | Pi 3B | V4L2/camera capture |
| `MockCameraProvider` | Host | Fixed frame replay |
| `UInputProvider` | Pi 3B | Synthetic input injection |
| `MockInputProvider` | Host | Logging only |

## IPC Protocol

### FramePacket (64-byte aligned)

```cpp
struct alignas(64) FramePacket {
    uint64_t timestamp;       // CLOCK_MONOTONIC
    uint32_t frame_id;        
    uint8_t  hand_count;
    uint8_t  flags;
    
    HandLandmarks hands[2];    // 21 landmarks × 2 hands
    
    bool     face_present;
    BBox     face_bbox;
    float    face_confidence;
    
    uint8_t  errors;
};
```

### Ring Buffer

- 4-frame lock-free ring buffer
- Atomic write index (`std::memory_order_release`)
- Reader polls read index (`std::memory_order_acquire`)
- No syscalls in hot path

## Dependency Graph

```
//src/app:enki_node
  └─ //src/providers/mediapipe:impl
       └─ //includes/enki:interfaces

//src/tests:orchestrator_test
  └─ //src/providers/mock:impl
       └─ //includes/enki:interfaces
```

## Execution Model

- CPU affinity: `taskset -c 2,3` (isolate vision to cores 2-3)
- Real-time scheduling: `chrt -f 50` (FIFO, priority 50)
- Memory: zRAM swap required on Pi 3B

## Gesture Mapping

| Gesture | Input Action |
|---------|-------------|
| Single finger extended | Relative mouse movement |
| Index + middle extended | Left click |
| No hand detected > N seconds | Check face → auto-lock |

## Error Handling

- **Fatal** (`std::unexpected<ErrorCode>`) - triggers watchdog
- **Recoverable** - logs, increments counter, triggers soft-reset at threshold