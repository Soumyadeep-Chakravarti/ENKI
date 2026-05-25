/**
 * @file enki_config.hpp
 * @brief Enki runtime configuration.
 */

#ifndef ENKI_CONFIG_ENKI_CONFIG_HPP
#define ENKI_CONFIG_ENKI_CONFIG_HPP

#include <cstdlib>
#include <string>

namespace enki {
namespace config {

constexpr const char *kAppName = "enki";
constexpr const char *kVersion = "0.1.0";

constexpr int kDefaultCameraWidth = 640;
constexpr int kDefaultCameraHeight = 480;
constexpr int kDefaultCameraFps = 30;

constexpr int kDefaultHandDetectionTimeout = 1000;
constexpr int kDefaultFaceDetectionTimeout = 5000;

constexpr int kDefaultIdleTimeoutSeconds = 30;
constexpr int kDefaultCursorSensitivity = 10;

constexpr const char *kDefaultShmName = "/enki_frame_buffer";

/**
 * @brief Runtime configuration struct.
 */
struct RuntimeConfig {
  int camera_width = kDefaultCameraWidth;
  int camera_height = kDefaultCameraHeight;
  int camera_fps = kDefaultCameraFps;
  int cursor_sensitivity = kDefaultCursorSensitivity;
  int idle_timeout_seconds = kDefaultIdleTimeoutSeconds;
  int click_debounce_ms = 300;
  float smoothing_factor = 0.3f;
  const char *camera_provider = "mock";
  const char *vision_provider = "mock";
  const char *input_provider = "mock";
};

/**
 * @brief Load runtime config from environment variables.
 * @return RuntimeConfig with values from env or defaults.
 *
 * Environment variables:
 * - ENKI_CAMERA_WIDTH, ENKI_CAMERA_HEIGHT, ENKI_CAMERA_FPS
 * - ENKI_CURSOR_SENSITIVITY, ENKI_IDLE_TIMEOUT
 * - ENKI_SMOOTHING_FACTOR, ENKI_CLICK_DEBOUNCE_MS
 * - ENKI_CAMERA_PROVIDER, ENKI_VISION_PROVIDER, ENKI_INPUT_PROVIDER
 */
RuntimeConfig LoadFromEnv();

/**
 * @brief Load runtime config from file.
 * @param path Path to JSON config file.
 * @return RuntimeConfig or default if file not found.
 */
RuntimeConfig LoadFromFile(const char *path);

} // namespace config
} // namespace enki

#endif