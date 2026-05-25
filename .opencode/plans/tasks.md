# ENKI Tasks

## Phase 1: Fix camera access

### Task 1.1: Fix camera ownership in main.cpp
- Always pass camera to vision provider via `CreateVisionProviderWithCamera`
- Remove the `camera_owned_by_vision` conditional branch
- Camera is only initialized through the vision provider

### Task 1.2: Clean up orchestrator
- Remove `camera_` member from Orchestrator (vision provider owns camera)
- Remove camera init/shutdown from orchestrator.cpp
- Update constructor to not take camera

### Task 1.3: Fix MockVisionProvider
- Always expects a non-null camera (remove nullptr tolerance)
- Initialize camera in MockVisionProvider::Initialize
- Shutdown camera in MockVisionProvider::Shutdown

### Task 1.4: Fix provider_factory
- Remove `CreateVisionProvider` (no-camera version), keep only `CreateVisionProviderWithCamera`
- Or make `CreateVisionProvider` require a camera parameter

### Task 1.5: Fix --capture-only mode
- Should work directly with camera provider before it's moved to vision

## Phase 2: Migrate to CMake + FetchContent ccap

### Task 2.1: Create CMakeLists.txt
- Minimum CMake 3.14, C++17
- FetchContent for ccap from GitHub
- Find/find_package for OpenCV
- Compile all ENKI sources
- Link against ccap::ccap and OpenCV

### Task 2.2: Update build.sh
- Call cmake configure + build
- Keep as thin wrapper

### Task 2.3: Add .gitignore entries
- build/ directory
- builds/ directory (or migrate to build/)

## Phase 3: Add CcapCameraProvider

### Task 3.1: Create ccap_camera_provider.hpp
- Implements ICameraProvider
- Wraps ccap::Provider

### Task 3.2: Create ccap_camera_provider.cpp
- Initialize → provider.set(properties) + provider.open() + provider.start()
- CaptureFrame → provider.grab() → map to CameraFrame
- Shutdown → provider.stop() + provider.close()

### Task 3.3: Update provider_factory
- Add "ccap" type to CreateCameraProvider

### Task 3.4: Update default config
- Switch default camera_provider to "ccap"

## Phase 4: Clean up

### Task 4.1: Remove duplicate initialization
- Single ownership: vision provider owns camera, initializes it

### Task 4.2: Test all modes
- Normal run
- --debug-show
- --debug-dump
- --capture-only
