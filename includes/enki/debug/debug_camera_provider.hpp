/**
 * @file debug_camera_provider.hpp
 * @brief Debug camera provider with visualization.
 */

#ifndef ENKI_DEBUG_CAMERA_PROVIDER_HPP
#define ENKI_DEBUG_CAMERA_PROVIDER_HPP

#include "../debug/debug_helpers.hpp"
#include "../providers/icamera_provider.hpp"

#include <memory>

namespace enki {

/**
 * @brief Debug camera wrapper - wraps another camera provider and adds
 * visualization.
 *
 * Shows camera feed in window and/or dumps frames to disk.
 */
class DebugCameraProvider : public ICameraProvider {
public:
  DebugCameraProvider(std::unique_ptr<ICameraProvider> inner,
                      const debug::DebugConfig &config = {});

  Result<CameraFrame> CaptureFrame() override;

  bool Initialize(int width, int height, int fps) override;

  void Shutdown() override;

  bool IsInitialized() const override;

private:
  std::unique_ptr<ICameraProvider> inner_;
  debug::DebugConfig config_;
  int frame_index_ = 0;
};

} // namespace enki

#endif
