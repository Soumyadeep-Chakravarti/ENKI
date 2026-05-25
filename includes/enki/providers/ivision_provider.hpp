/**
 * @file ivision_provider.hpp
 * @brief Vision provider interface.
 */

#ifndef ENKI_PROVIDERS_IVISION_PROVIDER_HPP
#define ENKI_PROVIDERS_IVISION_PROVIDER_HPP

#include "../ipc/frame_packet.hpp"
#include "../common/result.hpp"
#include <memory>

namespace enki {

/**
 * @brief Vision pipeline configuration.
 */
struct Config {
    std::string model_path;
    int max_hands = 2;
    bool enable_face_detection = false;
    int target_fps = 30;
};

/**
 * @brief Vision provider interface.
 *
 * Implement this to support different vision backends (MediaPipe, TensorFlow Lite, etc.).
 */
class IVisionProvider {
public:
    virtual ~IVisionProvider() = default;

    /**
     * @brief Get latest frame with detected landmarks.
     * @return Frame packet with hand/face data.
     */
    virtual Result<FramePacket> GetFrame() = 0;

    /**
     * @brief Initialize vision pipeline.
     * @param config Vision configuration.
     * @return true on success.
     */
    virtual bool Initialize(const Config&) = 0;

    /**
     * @brief Release vision resources.
     */
    virtual void Shutdown() = 0;

    /**
     * @brief Check if provider is initialized.
     * @return true if initialized.
     */
    virtual bool IsInitialized() const = 0;
};

}

#endif
