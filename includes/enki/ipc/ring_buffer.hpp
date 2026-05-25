/**
 * @file ring_buffer.hpp
 * @brief Lock-free ring buffer for inter-process communication.
 */

#ifndef ENKI_IPC_RING_BUFFER_HPP
#define ENKI_IPC_RING_BUFFER_HPP

#include "../ipc/frame_packet.hpp"
#include "../common/types.hpp"
#include <atomic>
#include <cstring>
#include <sys/mman.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <unistd.h>

namespace enki {

/**
 * @brief Lock-free single-producer single-consumer ring buffer.
 *
 * Uses POSIX shared memory for IPC.
 */
class RingBuffer {
public:
    RingBuffer() = default;
    ~RingBuffer();

    /**
     * @brief Initialize ring buffer with shared memory.
     * @param name Shared memory name (e.g., "/enki_frame_buffer").
     * @param frames Number of frame slots.
     * @return true on success.
     */
    bool Initialize(const char* name, int frames = kRingBufferSize);

    /**
     * @brief Write frame to buffer.
     * @param packet Frame data to write.
     */
    void Write(const FramePacket& packet);

    /**
     * @brief Read frame from buffer.
     * @param out Where to store read frame.
     * @return true if frame was available.
     */
    bool Read(FramePacket* out);

    /**
     * @brief Cleanup shared memory.
     */
    void Shutdown();

private:
    struct Header {
        std::atomic<uint32_t> write_idx;
        std::atomic<uint32_t> read_idx;
    };

    Header* header_ = nullptr;
    FramePacket* buffers_ = nullptr;
    size_t shm_size_ = 0;
    int shm_fd_ = -1;
    const char* shm_name_ = nullptr;
    int frames_ = kRingBufferSize;
    bool is_owner_ = false;
};

}

#endif
