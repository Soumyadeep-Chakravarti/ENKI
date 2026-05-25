#include "enki/providers/v4l2_camera_provider.hpp"
#include "enki/common/result.hpp"
#include <stdio.h>
#include <cerrno>
#include <cstring>

namespace enki {

V4L2CameraProvider::V4L2CameraProvider() : current_buffer_(-1) {}

V4L2CameraProvider::~V4L2CameraProvider() {
    Shutdown();
}

bool V4L2CameraProvider::Initialize(int width, int height, int fps) {
    if (initialized_) {
        return false;
    }

    width_ = width;
    height_ = height;
    fps_ = fps;

    fd_ = open(device_path_, O_RDWR);
    if (fd_ < 0) {
        return false;
    }

    struct v4l2_capability cap;
    if (ioctl(fd_, VIDIOC_QUERYCAP, &cap) < 0) {
        close(fd_);
        fd_ = -1;
        fprintf(stderr, "[V4L2] VIDIOC_QUERYCAP failed\n");
        return false;
    }

    if (!(cap.capabilities & V4L2_CAP_STREAMING)) {
        fprintf(stderr, "[V4L2] Device does not support streaming\n");
        close(fd_);
        fd_ = -1;
        return false;
    }

    if (!SetFormat(width, height, fps)) {
        close(fd_);
        fd_ = -1;
        return false;
    }

    if (!StartCapture()) {
        close(fd_);
        fd_ = -1;
        return false;
    }

    initialized_ = true;
    return true;
}

bool V4L2CameraProvider::SetFormat(int width, int height, int fps) {
    struct v4l2_format fmt;
    std::memset(&fmt, 0, sizeof(fmt));
    fmt.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
    fmt.fmt.pix.width = width;
    fmt.fmt.pix.height = height;
    fmt.fmt.pix.pixelformat = V4L2_PIX_FMT_RGB24;
    fmt.fmt.pix.field = V4L2_FIELD_ANY;

    if (ioctl(fd_, VIDIOC_S_FMT, &fmt) < 0) {
        fprintf(stderr, "[V4L2] Failed to set format\n");
        return false;
    }

    if (fmt.fmt.pix.width != static_cast<uint32_t>(width) || 
        fmt.fmt.pix.height != static_cast<uint32_t>(height)) {
        fprintf(stderr, "[V4L2] Format not supported, requested %dx%d, got %dx%d\n",
                width, height, fmt.fmt.pix.width, fmt.fmt.pix.height);
        return false;
    }

    width_ = fmt.fmt.pix.width;
    height_ = fmt.fmt.pix.height;

    return true;
}

bool V4L2CameraProvider::StartCapture() {
    struct v4l2_requestbuffers req;
    std::memset(&req, 0, sizeof(req));
    req.count = 4;
    req.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
    req.memory = V4L2_MEMORY_MMAP;

    if (ioctl(fd_, VIDIOC_REQBUFS, &req) < 0) {
        fprintf(stderr, "[V4L2] VIDIOC_REQBUFS failed\n");
        return false;
    }

    if (req.count < 2) {
        fprintf(stderr, "[V4L2] Not enough buffers\n");
        return false;
    }

    if (req.count > 16) req.count = 16;
    buffer_count_ = req.count;

    for (unsigned int i = 0; i < req.count; i++) {
        struct v4l2_buffer buf;
        std::memset(&buf, 0, sizeof(buf));
        buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
        buf.memory = V4L2_MEMORY_MMAP;
        buf.index = i;

        if (ioctl(fd_, VIDIOC_QUERYBUF, &buf) < 0) {
            fprintf(stderr, "[V4L2] VIDIOC_QUERYBUF failed\n");
            return false;
        }

        buffers_[i].size = buf.length;
        buffers_[i].data = static_cast<uint8_t*>(
            mmap(nullptr, buf.length, PROT_READ | PROT_WRITE, 
                MAP_SHARED, fd_, buf.m.offset
        )
        );

        if (buffers_[i].data == MAP_FAILED) {
            fprintf(stderr, "[V4L2] mmap failed\n");
            buffers_[i].data = nullptr;
            return false;
        }
    }

    for (unsigned int i = 0; i < req.count; i++) {
        struct v4l2_buffer buf;
        std::memset(&buf, 0, sizeof(buf));
        buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
        buf.memory = V4L2_MEMORY_MMAP;
        buf.index = i;

        if (ioctl(fd_, VIDIOC_QBUF, &buf) < 0) {
            fprintf(stderr, "[V4L2] VIDIOC_QBUF failed\n");
            return false;
        }
    }

    enum v4l2_buf_type type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
    if (ioctl(fd_, VIDIOC_STREAMON, &type) < 0) {
        fprintf(stderr, "[V4L2] VIDIOC_STREAMON failed\n");
        return false;
    }

    return true;
}

bool V4L2CameraProvider::StopCapture() {
    enum v4l2_buf_type type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
    ioctl(fd_, VIDIOC_STREAMOFF, &type);

    for (int i = 0; i < buffer_count_; i++) {
        if (buffers_[i].data && buffers_[i].data != MAP_FAILED) {
            munmap(buffers_[i].data, buffers_[i].size);
        }
        buffers_[i].data = nullptr;
    }
    buffer_count_ = 0;

    return true;
}

void V4L2CameraProvider::Shutdown() {
    if (!initialized_) {
        return;
    }

    StopCapture();

    if (fd_ >= 0) {
        close(fd_);
        fd_ = -1;
    }

    initialized_ = false;
}

Result<CameraFrame> V4L2CameraProvider::CaptureFrame() {
    if (!initialized_) {
        return Result<CameraFrame>::Err(ErrorCode::PROVIDER_NOT_INITIALIZED);
    }

    // Re-queue the previous buffer before dequeuing a new one.
    // This allows the consumer to use the frame until the next capture.
    if (current_buffer_ != -1) {
        ReleaseFrame(current_buffer_);
        current_buffer_ = -1;
    }

    struct v4l2_buffer buf;
    std::memset(&buf, 0, sizeof(buf));
    buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
    buf.memory = V4L2_MEMORY_MMAP;

    if (ioctl(fd_, VIDIOC_DQBUF, &buf) < 0) {
        return Result<CameraFrame>::Err(ErrorCode::CAMERA_HARDWARE_FAILURE);
    }

    current_buffer_ = buf.index;
    frame_timestamp_ = buf.timestamp.tv_sec * 1000 + buf.timestamp.tv_usec / 1000;

    CameraFrame frame;
    frame.data = buffers_[buf.index].data;
    frame.width = width_;
    frame.height = height_;
    frame.stride = width_ * 3;
    frame.timestamp = frame_timestamp_;

    // Note: In a production Zero-Copy system, we would delay VIDIOC_QBUF 
    // until the consumer is done. For now, we assume the provider 
    // copies the data or processes it before the next CaptureFrame() call.
    // However, we MUST NOT QBUF before returning the pointer.
    
    return Result<CameraFrame>::Ok(frame);
}

void V4L2CameraProvider::ReleaseFrame(int index) {
    struct v4l2_buffer qbuf;
    std::memset(&qbuf, 0, sizeof(qbuf));
    qbuf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
    qbuf.memory = V4L2_MEMORY_MMAP;
    qbuf.index = index;
    ioctl(fd_, VIDIOC_QBUF, &qbuf);
}

bool V4L2CameraProvider::IsInitialized() const {
    return initialized_;
}

}