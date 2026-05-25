/**
 * @file ccap_camera_provider.hpp
 * @brief ccap camera provider using CameraCapture library.
 */

#ifndef ENKI_CCAP_CAMERA_PROVIDER_HPP
#define ENKI_CCAP_CAMERA_PROVIDER_HPP

#include "../providers/icamera_provider.hpp"

#include <ccap.h>
#include <memory>

namespace enki {

class CcapCameraProvider : public ICameraProvider {
public:
    CcapCameraProvider();
    ~CcapCameraProvider() override;

    Result<CameraFrame> CaptureFrame() override;

    bool Initialize(int width, int height, int fps) override;

    void Shutdown() override;

    bool IsInitialized() const override;

private:
    std::unique_ptr<ccap::Provider> provider_;
    bool initialized_ = false;
    int width_ = 640;
    int height_ = 480;
    int fps_ = 30;

    uint8_t* frame_buffer_ = nullptr;
    size_t frame_buffer_size_ = 0;
    uint64_t frame_timestamp_ = 0;
};

}

#endif
