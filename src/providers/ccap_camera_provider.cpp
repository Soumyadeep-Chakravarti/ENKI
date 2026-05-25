#include "enki/providers/ccap_camera_provider.hpp"
#include "enki/common/result.hpp"
#include <stdio.h>
#include <cstring>
#include <cstdlib>

namespace enki {

CcapCameraProvider::CcapCameraProvider()
    : provider_(std::make_unique<ccap::Provider>()) {}

CcapCameraProvider::~CcapCameraProvider() {
    Shutdown();
    if (frame_buffer_) {
        free(frame_buffer_);
        frame_buffer_ = nullptr;
    }
}

bool CcapCameraProvider::Initialize(int width, int height, int fps) {
    if (initialized_) {
        return false;
    }

    width_ = width;
    height_ = height;
    fps_ = fps;

    provider_->set(ccap::PropertyName::Width, static_cast<double>(width));
    provider_->set(ccap::PropertyName::Height, static_cast<double>(height));
    provider_->set(ccap::PropertyName::FrameRate, static_cast<double>(fps));
    provider_->set(ccap::PropertyName::PixelFormatOutput,
                   static_cast<double>(ccap::PixelFormat::RGB24));

    if (!provider_->open("", true)) {
        fprintf(stderr, "[CCAP] Failed to open camera\n");
        return false;
    }

    size_t needed = static_cast<size_t>(width) * height * 3;
    if (needed > frame_buffer_size_) {
        if (frame_buffer_) free(frame_buffer_);
        frame_buffer_ = static_cast<uint8_t*>(malloc(needed));
        frame_buffer_size_ = needed;
    }

    initialized_ = true;
    return true;
}

Result<CameraFrame> CcapCameraProvider::CaptureFrame() {
    if (!initialized_) {
        return Result<CameraFrame>::Err(ErrorCode::PROVIDER_NOT_INITIALIZED);
    }

    auto frame = provider_->grab(3000);
    if (!frame) {
        return Result<CameraFrame>::Err(ErrorCode::CAMERA_HARDWARE_FAILURE);
    }

    size_t bytes = static_cast<size_t>(frame->width) * frame->height * 3;
    if (bytes > frame_buffer_size_) {
        if (frame_buffer_) free(frame_buffer_);
        frame_buffer_ = static_cast<uint8_t*>(malloc(bytes));
        frame_buffer_size_ = bytes;
    }

    if (frame->data[0]) {
        memcpy(frame_buffer_, frame->data[0], bytes);
    }

    frame_timestamp_ = frame->timestamp / 1000000;

    CameraFrame result;
    result.data = frame_buffer_;
    result.width = static_cast<int>(frame->width);
    result.height = static_cast<int>(frame->height);
    result.stride = static_cast<int>(frame->width) * 3;
    result.timestamp = frame_timestamp_;

    return Result<CameraFrame>::Ok(result);
}

void CcapCameraProvider::Shutdown() {
    if (!initialized_) {
        return;
    }

    provider_->stop();
    provider_->close();
    initialized_ = false;
}

bool CcapCameraProvider::IsInitialized() const {
    return initialized_;
}

}
