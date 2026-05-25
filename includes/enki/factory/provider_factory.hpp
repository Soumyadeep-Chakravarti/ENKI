/**
 * @file provider_factory.hpp
 * @brief Provider factory for dependency injection.
 */

#ifndef ENKI_FACTORY_PROVIDER_FACTORY_HPP
#define ENKI_FACTORY_PROVIDER_FACTORY_HPP

#include "../providers/ivision_provider.hpp"
#include "../providers/icamera_provider.hpp"
#include "../providers/iinput_provider.hpp"
#include "../debug/debug_helpers.hpp"

#include <memory>
#include <string>

namespace enki {

/**
 * @brief Factory for creating provider instances.
 *
 * Supports "mock" provider type for testing. Add real implementations
 * (libcamera, MediaPipe, libuinput) by registering them here.
 */
class ProviderFactory {
public:
    ProviderFactory() = delete;

    /**
     * @brief Create vision provider with camera integration.
     * @param type Provider type ("mock").
     * @param camera Camera provider to use for frame capture.
     * @return Provider instance or nullptr on error.
     */
    static std::unique_ptr<IVisionProvider> CreateVisionProviderWithCamera(
        const std::string& type,
        std::unique_ptr<ICameraProvider> camera
    );

    /**
     * @brief Create camera provider.
     * @param type Provider type ("mock", "v4l2").
     * @return Provider instance or nullptr on error.
     */
    static std::unique_ptr<ICameraProvider> CreateCameraProvider(const std::string& type);

    /**
     * @brief Create input provider.
     * @param type Provider type ("mock").
     * @return Provider instance or nullptr on error.
     */
    static std::unique_ptr<IInputProvider> CreateInputProvider(const std::string& type);

    /**
     * @brief Create debug camera provider wrapper.
     * @param inner Inner camera provider to wrap.
     * @param config Debug configuration.
     * @return Wrapped provider with debug visualization.
     */
    static std::unique_ptr<ICameraProvider> CreateDebugCamera(
        std::unique_ptr<ICameraProvider> inner,
        const debug::DebugConfig& config
    );
};

}

#endif
