/**
 * @file errors.hpp
 * @brief Error codes.
 */

#ifndef ENKI_COMMON_ERRORS_HPP
#define ENKI_COMMON_ERRORS_HPP

#include <expected>

namespace enki {

/**
 * @brief Error codes used throughout Enki.
 */
enum class ErrorCode {
  OK = 0,
  CAMERA_HARDWARE_FAILURE,
  INFERENCE_GRAPH_CORRUPT,
  SHARED_MEMORY_UNAVAILABLE,
  HAND_DETECTION_TIMEOUT,
  FACE_DETECTION_TIMEOUT,
  PROVIDER_NOT_INITIALIZED,
  ALREADY_INITIALIZED,
};

} // namespace enki

#endif