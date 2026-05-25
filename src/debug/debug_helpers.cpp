#include "enki/debug/debug_helpers.hpp"
#include "enki/ipc/frame_packet.hpp"
#include <stdio.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <unistd.h>
#ifdef ENABLE_OPENCV
#include <opencv2/opencv.hpp>
#endif

namespace enki {
namespace debug {

bool InitWindow() {
#ifdef ENABLE_OPENCV
    cv::namedWindow("Codex Camera", cv::WINDOW_NORMAL);
    cv::resizeWindow("Codex Camera", 640, 480);
    return true;
#else
    return false;
#endif
}

void ShowFrame(const CameraFrame& frame) {
#ifdef ENABLE_OPENCV
    if (!frame.data) return;

    cv::Mat img(frame.height, frame.width, CV_8UC3, frame.data);
    cv::imshow("Codex Camera", img);
    cv::waitKey(1);
#else
    (void)frame;
#endif
}

void ShowAnnotatedFrame(const FramePacket& packet) {
#ifdef ENABLE_OPENCV
    cv::Mat img(480, 640, CV_8UC3, cv::Scalar(0, 0, 0));

    for (uint8_t i = 0; i < packet.hand_count; i++) {
        DrawLandmarks(packet, img.data, img.cols, img.rows);
    }

    cv::imshow("Codex Camera", img);
    cv::waitKey(1);
#else
    (void)packet;
#endif
}

void DrawLandmarks(const FramePacket& packet, uint8_t* frame_data, int width, int height) {
#ifdef ENABLE_OPENCV
    cv::Mat img(height, width, CV_8UC3, frame_data);

    for (uint8_t h = 0; h < packet.hand_count; h++) {
        const auto& hand = packet.hands[h];

        for (int j = 0; j < 21; j++) {
            int x = static_cast<int>(hand.points[j * 3] * width);
            int y = static_cast<int>(hand.points[j * 3 + 1] * height);

            cv::circle(img, cv::Point(x, y), 5,
                cv::Scalar(0, 255, 0), -1);
        }
    }
#else
    (void)packet;
    (void)frame_data;
    (void)width;
    (void)height;
#endif
}

#include <fcntl.h>

void DumpFrame(const CameraFrame& frame, int index) {
    if (!frame.data) return;

    mkdir("./debug_output", 0755);

    char path[256];
    snprintf(path, sizeof(path), "./debug_output/frame_%06d.raw", index);

    int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd >= 0) {
        write(fd, frame.data, frame.width * frame.height * 3);
        close(fd);
    }
}

void DumpDetection(const FramePacket& packet, int index) {
    char path[256];
    snprintf(path, sizeof(path), "./debug_output/detection_%06d.json", index);

    int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd < 0) return;

    dprintf(fd, "{\n");
    dprintf(fd, "  \"frame_id\": %u,\n", packet.frame_id);
    dprintf(fd, "  \"hand_count\": %d,\n", (int)packet.hand_count);
    dprintf(fd, "  \"hands\": [\n");

    for (uint8_t h = 0; h < packet.hand_count; h++) {
        dprintf(fd, "    {\n");
        dprintf(fd, "      \"points\": [");
        const auto& hand = packet.hands[h];
        for (int j = 0; j < 21; j++) {
            dprintf(fd, "%f, %f", hand.points[j*3], hand.points[j*3+1]);
            if (j < 20) dprintf(fd, ", ");
        }
        dprintf(fd, "]\n");
        dprintf(fd, "    }");
        if (h < packet.hand_count - 1) dprintf(fd, ",");
        dprintf(fd, "\n");
    }

    dprintf(fd, "  ]\n");
    dprintf(fd, "}\n");
    close(fd);
}

}

}