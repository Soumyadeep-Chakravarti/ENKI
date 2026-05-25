/**
 * @file debug_helpers.hpp
 * @brief Debug utilities for development and testing.
 */

#ifndef ENKI_DEBUG_HELPERS_HPP
#define ENKI_DEBUG_HELPERS_HPP

#include "../ipc/frame_packet.hpp"
#include "../providers/icamera_provider.hpp"

#include <fstream>
#include <string>
#include <vector>

#ifdef ENABLE_OPENCV

#include <opencv2/imgproc.hpp>
#include <opencv2/opencv.hpp>

#endif

namespace enki {
namespace debug {

/**
 * @brief Debug mode configuration.
 */
struct DebugConfig {
  bool show_window = false;
  bool dump_frames = false;
  bool annotate_detection = false;
  std::string dump_path = "./debug_output";
  int dump_interval_frames = 100;
};

/**
 * @brief Initialize debug window (no-op if OpenCV unavailable).
 */
bool InitWindow();

/**
 * @brief Show frame in debug window.
 */
void ShowFrame(const CameraFrame &frame);

/**
 * @brief Show annotated frame with hand landmarks.
 */
void ShowAnnotatedFrame(const FramePacket &packet);

/**
 * @brief Dump frame to file.
 * @param frame Camera frame to dump.
 * @param index Frame index.
 */
void DumpFrame(const CameraFrame &frame, int index);

/**
 * @brief Dump detection results to JSON.
 * @param packet Frame packet.
 * @param index Frame index.
 */
void DumpDetection(const FramePacket &packet, int index);

/**
 * @brief Draw hand landmarks on image for visualization.
 */
void DrawLandmarks(const FramePacket &packet, uint8_t *frame_data, int width,
                   int height);

} // namespace debug
} // namespace enki

#endif
