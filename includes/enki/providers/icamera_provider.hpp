/**
 * @file icamera_provider.hpp
 * @brief Camera provider interface.
 */

#ifndef ENKI_PROVIDERS_ICAMERA_PROVIDER_HPP
#define ENKI_PROVIDERS_ICAMERA_PROVIDER_HPP

#include "../common/result.hpp"
#include <cstdint>

namespace enki {

/**
 * @brief Camera frame data.
 */
struct CameraFrame {
    uint8_t* data;
    int width;
    int height;
    int stride;
    uint64_t timestamp;
};

/**
 * @brief Camera provider interface.
 *
 * Implement this to support different camera backends (libcamera, v4l2, etc.).
 */
class ICameraProvider {
public:
    virtual ~ICameraProvider() = default;

    /**
     * @brief Capture a frame from the camera.
     * @return Frame data or error.
     */
    virtual Result<CameraFrame> CaptureFrame() = 0;

    /**
     * @brief Initialize camera with resolution and FPS.
     * @param width Frame width in pixels.
     * @param height Frame height in pixels.
     * @param target_fps Target frames per second.
     * @return true on success.
     */
    virtual bool Initialize(int width, int height, int fps) = 0;

    /**
     * @brief Release camera resources.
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
