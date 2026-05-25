#ifndef ENKI_PROVIDERS_MOCK_VISION_PROVIDER_HPP
#define ENKI_PROVIDERS_MOCK_VISION_PROVIDER_HPP

#include "../providers/ivision_provider.hpp"
#include "../providers/icamera_provider.hpp"
#include "../common/result.hpp"
#include <memory>

namespace enki {

class MockVisionProvider : public IVisionProvider {
public:
    MockVisionProvider(std::unique_ptr<ICameraProvider> camera)
        : camera_(std::move(camera)) {}

    Result<FramePacket> GetFrame() override {
        FramePacket packet{};
        packet.timestamp = 0;
        packet.frame_id = frame_id_++;
        packet.hand_count = 0;

        auto result = camera_->CaptureFrame();
        if (result.ok) {
            packet.timestamp = result.value().timestamp;
        }

        return Result<FramePacket>::Ok(packet);
    }

    bool Initialize(const Config& config) override {
        if (!camera_->IsInitialized()) {
            int width = config.target_fps > 0 ? 640 : 0;
            int height = config.target_fps > 0 ? 480 : 0;
            if (!camera_->Initialize(width, height, config.target_fps)) {
                return false;
            }
        }
        initialized_ = true;
        return true;
    }

    void Shutdown() override {
        if (camera_) camera_->Shutdown();
        initialized_ = false;
    }

    bool IsInitialized() const override {
        return initialized_;
    }

private:
    std::unique_ptr<ICameraProvider> camera_;
    bool initialized_ = false;
    uint32_t frame_id_ = 0;
};

}

#endif
