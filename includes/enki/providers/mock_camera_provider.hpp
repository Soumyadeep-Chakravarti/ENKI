/**
 * @file mock_camera_provider.hpp
 * @brief Mock camera provider for testing.
 */

#ifndef ENKI_PROVIDERS_MOCK_CAMERA_PROVIDER_HPP
#define ENKI_PROVIDERS_MOCK_CAMERA_PROVIDER_HPP

#include "../providers/icamera_provider.hpp"
#include "../common/result.hpp"
#include <memory>

namespace enki {

/**
 * @brief Mock camera provider - returns empty frames.
 *
 * Use for development and testing without camera hardware.
 */
class MockCameraProvider : public ICameraProvider {
public:
    MockCameraProvider() = default;

    /**
     * @brief Return empty frame with configured dimensions.
     * @return Frame with zeroed data pointer.
     */
    Result<CameraFrame> CaptureFrame() override;

    /**
     * @brief Store configuration.
     * @return true.
     */
    bool Initialize(int width, int height, int fps) override;

    /**
     * @brief Mark as uninitialized.
     */
    void Shutdown() override;

    /**
     * @brief Check initialization state.
     * @return initialization state.
     */
    bool IsInitialized() const override;

private:
    bool initialized_ = false;
    int width_ = 640;
    int height_ = 480;
    int fps_ = 30;
};

Result<CameraFrame> MockCameraProvider::CaptureFrame() {
    if (!initialized_) {
        return Result<CameraFrame>::Err(ErrorCode::PROVIDER_NOT_INITIALIZED);
    }

    CameraFrame frame{};
    frame.width = width_;
    frame.height = height_;
    frame.timestamp = 0;
    frame.stride = width_ * 3;
    return Result<CameraFrame>::Ok(frame);
}

bool MockCameraProvider::Initialize(int width, int height, int fps) {
    width_ = width;
    height_ = height;
    fps_ = fps;
    initialized_ = true;
    return true;
}

void MockCameraProvider::Shutdown() {
    initialized_ = false;
}

bool MockCameraProvider::IsInitialized() const {
    return initialized_;
}

}

#endif
