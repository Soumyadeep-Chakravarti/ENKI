/**
 * @file frame_packet.hpp
 * @brief Inter-process frame data structures.
 */

#ifndef ENKI_IPC_FRAME_PACKET_HPP
#define ENKI_IPC_FRAME_PACKET_HPP

#include "../common/errors.hpp"
#include "../common/types.hpp"

namespace enki {

/**
 * @brief Frame packet for shared memory transfer.
 *
 * Padded to 64-byte cache line to prevent false sharing.
 * Contains hand and face detection results.
 *
 * @note Total size: 768 bytes (64 * 12).
 */
struct alignas(64) FramePacket {
  uint64_t timestamp;
  uint32_t frame_id;
  uint8_t hand_count;
  uint8_t flags;
  uint16_t reserved;

  HandLandmarks hands[2];

  bool face_present;
  BBox face_bbox;
  float face_confidence;

  uint8_t errors;
  // Padding automatically handled by alignas(64) to 768 bytes (64 * 12)
};

static_assert(sizeof(FramePacket) == 768,
              "FramePacket size must be 768 bytes for 64-byte alignment");
static_assert(sizeof(FramePacket) % 64 == 0,
              "FramePacket must be multiple of 64 bytes");

} // namespace enki

#endif
