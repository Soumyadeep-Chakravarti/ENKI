#include "enki/debug/debug_camera_provider.hpp"
#include "enki/debug/debug_helpers.hpp"
#include <sys/stat.h>
#include <iostream>

namespace enki {

DebugCameraProvider::DebugCameraProvider(
    std::unique_ptr<ICameraProvider> inner,
    const debug::DebugConfig& config
) : inner_(std::move(inner))
  , config_(config) {}

Result<CameraFrame> DebugCameraProvider::CaptureFrame() {
    auto result = inner_->CaptureFrame();
    if (!result.ok) {
        return result;
    }

    if (config_.show_window) {
        debug::ShowFrame(result.value());
    }

    if (config_.dump_frames && frame_index_ % config_.dump_interval_frames == 0) {
        debug::DumpFrame(result.value(), frame_index_);
    }

    frame_index_++;
    return result;
}

bool DebugCameraProvider::Initialize(int width, int height, int fps) {
    if (config_.show_window) {
        debug::InitWindow();
    }

    if (config_.dump_frames) {
        mkdir(config_.dump_path.c_str(), 0755);
    }

    return inner_->Initialize(width, height, fps);
}

void DebugCameraProvider::Shutdown() {
    inner_->Shutdown();
}

bool DebugCameraProvider::IsInitialized() const {
    return inner_->IsInitialized();
}

}