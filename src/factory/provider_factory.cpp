#include "enki/factory/provider_factory.hpp"
#include "enki/providers/mock_vision_provider.hpp"
#include "enki/providers/mock_camera_provider.hpp"
#include "enki/providers/mock_input_provider.hpp"
#include "enki/providers/v4l2_camera_provider.hpp"
#include "enki/providers/ccap_camera_provider.hpp"
#include "enki/debug/debug_camera_provider.hpp"

namespace enki {

std::unique_ptr<IVisionProvider> ProviderFactory::CreateVisionProviderWithCamera(
    const std::string& type,
    std::unique_ptr<ICameraProvider> camera
) {
    if (type == "mock") {
        return std::make_unique<MockVisionProvider>(std::move(camera));
    }
    return nullptr;
}

std::unique_ptr<ICameraProvider> ProviderFactory::CreateCameraProvider(const std::string& type) {
    if (type == "mock") {
        return std::make_unique<MockCameraProvider>();
    }
    if (type == "v4l2") {
        return std::make_unique<V4L2CameraProvider>();
    }
    if (type == "ccap") {
        return std::make_unique<CcapCameraProvider>();
    }
    return nullptr;
}

std::unique_ptr<IInputProvider> ProviderFactory::CreateInputProvider(const std::string& type) {
    if (type == "mock") {
        return std::make_unique<MockInputProvider>();
    }
    return nullptr;
}

std::unique_ptr<ICameraProvider> ProviderFactory::CreateDebugCamera(
    std::unique_ptr<ICameraProvider> inner,
    const debug::DebugConfig& config
) {
    return std::make_unique<DebugCameraProvider>(std::move(inner), config);
}

}
