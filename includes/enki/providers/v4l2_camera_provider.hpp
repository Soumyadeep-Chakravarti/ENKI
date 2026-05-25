/**
 * @file v4l2_camera_provider.hpp
 * @brief V4L2 camera provider for Linux.
 */

#ifndef ENKI_V4L2_CAMERA_PROVIDER_HPP
#define ENKI_V4L2_CAMERA_PROVIDER_HPP

#include "../providers/icamera_provider.hpp"

#include <fcntl.h>
#include <unistd.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <linux/videodev2.h>
#include <cstring>

namespace enki {

class V4L2CameraProvider : public ICameraProvider {
public:
    V4L2CameraProvider();
    ~V4L2CameraProvider() override;

    Result<CameraFrame> CaptureFrame() override;

    bool Initialize(int width, int height, int fps) override;

    void Shutdown() override;

    bool IsInitialized() const override;

private:
    void ReleaseFrame(int index);

private:
    bool SetFormat(int width, int height, int fps);
    bool StartCapture();
    bool StopCapture();

    int fd_ = -1;
    bool initialized_ = false;
    int width_ = 640;
    int height_ = 480;
    int fps_ = 30;

    struct Buffer {
        uint8_t* data;
        size_t size;
    };

    Buffer buffers_[16];
    int buffer_count_ = 0;
    int current_buffer_ = -1;

    uint64_t frame_timestamp_ = 0;
    const char* device_path_;
};

}

#endif
