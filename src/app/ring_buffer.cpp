#include "enki/ipc/ring_buffer.hpp"
#include <sys/mman.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <unistd.h>
#include <cstring>
#include <cerrno>
#include <cstdio>

namespace enki {

bool RingBuffer::Initialize(const char* name, int frames) {
    shm_name_ = name;
    frames_ = frames;
    // Layout size: header (indices) + frame array
    shm_size_ = sizeof(Header) + sizeof(FramePacket) * frames_; 

    shm_fd_ = shm_open(name, O_RDWR | O_CREAT, 0666);
    if (shm_fd_ < 0) {
        return false;
    }

    struct stat st;
    if (fstat(shm_fd_, &st) == 0 && st.st_size == 0) {
        if (ftruncate(shm_fd_, shm_size_) != 0) {
            close(shm_fd_);
            return false;
        }
        is_owner_ = true;
    }

    void* ptr = mmap(nullptr, shm_size_, PROT_READ | PROT_WRITE, MAP_SHARED, shm_fd_, 0);
    if (ptr == MAP_FAILED) {
        close(shm_fd_);
        return false;
    }

    header_ = static_cast<Header*>(ptr);
    buffers_ = reinterpret_cast<FramePacket*>(static_cast<char*>(ptr) + sizeof(Header));

    if (is_owner_) {
        header_->write_idx.store(0, std::memory_order_relaxed);
        header_->read_idx.store(0, std::memory_order_relaxed);
    }

    return true;
}

RingBuffer::~RingBuffer() {
    Shutdown();
}

void RingBuffer::Shutdown() {
    if (header_) {
        munmap(header_, shm_size_);
        header_ = nullptr;
        buffers_ = nullptr;
    }
    if (shm_fd_ >= 0) {
        close(shm_fd_);
        shm_fd_ = -1;
    }
    if (is_owner_ && shm_name_) {
        shm_unlink(shm_name_);
        shm_name_ = nullptr;
    }
}

void RingBuffer::Write(const FramePacket& packet) {
    if (!header_ || !buffers_) return;

    uint32_t w = header_->write_idx.load(std::memory_order_relaxed);
    uint32_t r = header_->read_idx.load(std::memory_order_acquire);
    
    if (((w + 1) % frames_) == r) {
        return; // Full
    }

    std::memcpy(&buffers_[w], &packet, sizeof(FramePacket));
    header_->write_idx.store((w + 1) % frames_, std::memory_order_release);
}

bool RingBuffer::Read(FramePacket* out) {
    if (!header_ || !buffers_ || !out) return false;

    uint32_t w = header_->write_idx.load(std::memory_order_acquire);
    uint32_t r = header_->read_idx.load(std::memory_order_relaxed);

    if (r == w) {
        return false; // Empty
    }

    std::memcpy(out, &buffers_[r], sizeof(FramePacket));
    header_->read_idx.store((r + 1) % frames_, std::memory_order_release);
    return true;
}

} // namespace enki
