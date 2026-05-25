/**
 * @file types.hpp
 * @brief Common type definitions.
 */

#ifndef ENKI_COMMON_TYPES_HPP
#define ENKI_COMMON_TYPES_HPP

#include <cstdint>
#include <string>

namespace enki {

constexpr float kNormalizedMin = 0.0f;
constexpr float kNormalizedMax = 1.0f;
constexpr int kMaxHands = 2;
constexpr int kHandLandmarks = 21;
constexpr int kRingBufferSize = 4;

/**
 * @brief Hand landmark data.
 *
 * Contains 21 3D points (x, y, z) and per-point confidence.
 */
struct HandLandmarks {
  float points[kHandLandmarks * 3];
  float confidence[kHandLandmarks];
};

/**
 * @brief Bounding box.
 */
struct BBox {
  float x, y, width, height;
};

} // namespace enki

#endif