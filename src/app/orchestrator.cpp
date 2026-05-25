#include "enki/app/orchestrator.hpp"
#include "enki/common/errors.hpp"
#include <stdio.h>
#include <unistd.h>
#include <time.h>
#include <sys/time.h>
#include <math.h>

#include <atomic>

namespace enki {

extern std::atomic<bool> g_running;

namespace {
constexpr int kIndexFingerTip = 8;
constexpr int kMiddleFingerTip = 12;
constexpr int kCursorSensitivity = 10;
}

Orchestrator::Orchestrator(
    std::unique_ptr<IVisionProvider> vision,
    std::unique_ptr<IInputProvider> input
) : vision_(std::move(vision))
  , input_(std::move(input))
{}

bool Orchestrator::Initialize() {
    if (initialized_) {
        return false;
    }

    Config vision_config;
    vision_config.max_hands = 2;
    vision_config.enable_face_detection = true;
    vision_config.target_fps = 30;

    if (!vision_->Initialize(vision_config)) {
        printf("[ENKI] Vision init failed\n");
        return false;
    }

    if (!input_->Initialize()) {
        printf("[ENKI] Input init failed\n");
        return false;
    }

    initialized_ = true;
    return true;
}

void Orchestrator::Run() {
    struct timespec ts;
    while (enki::g_running) {
        clock_gettime(CLOCK_MONOTONIC, &ts);
        uint64_t start_us = ts.tv_sec * 1000000 + ts.tv_nsec / 1000;

        auto result = vision_->GetFrame();
        if (result.ok) {
            ProcessGesture(result.value());
        }

        clock_gettime(CLOCK_MONOTONIC, &ts);
        uint64_t end_us = ts.tv_sec * 1000000 + ts.tv_nsec / 1000;
        uint64_t elapsed = end_us - start_us;

        if (elapsed < 33333) {
            usleep(33333 - elapsed);
        } else {
            usleep(100);
        }
    }
}

void Orchestrator::OnIdleTimeout() {
    printf("[ENKI] Idle timeout - releasing input\n");
    input_->InjectMouseMove(0, 0);
}

void Orchestrator::Shutdown() {
    running_ = false;
    vision_->Shutdown();
    input_->Shutdown();
    initialized_ = false;
}

void Orchestrator::ProcessGesture(const FramePacket& packet) {
    if (packet.hand_count == 0) {
        idle_counter_++;
        const int idle_threshold = idle_timeout_seconds_ * 30;
        if (idle_counter_ >= idle_threshold) {
            OnIdleTimeout();
        }
        return;
    }

    idle_counter_ = 0;

    for (uint8_t i = 0; i < packet.hand_count; i++) {
        const auto& hand = packet.hands[i];
        ProcessMouseMove(hand);
    }

    if (packet.hand_count >= 2) {
        bool index_ext = packet.hands[0].confidence[kIndexFingerTip] > 0.5f;
        bool middle_ext = packet.hands[0].confidence[kMiddleFingerTip] > 0.5f;

        if (index_ext && middle_ext) {
            struct timespec ts;
            clock_gettime(CLOCK_MONOTONIC, &ts);
            uint64_t now_ms = ts.tv_sec * 1000 + ts.tv_nsec / 1000000;

            if (now_ms - last_click_time_ > click_debounce_ms_) {
                last_click_time_ = now_ms;
                ProcessClick();
            }
        }
    }
}

void Orchestrator::ResetTracking() {
    tracking_initialized_ = false;
}

void Orchestrator::ProcessMouseMove(const HandLandmarks& hand) {
    int base_idx = kIndexFingerTip * 3;
    float raw_x = hand.points[base_idx];
    float raw_y = hand.points[base_idx + 1];

    smooth_x_ = smooth_x_ * (1.0f - smoothing_factor_) + raw_x * smoothing_factor_;
    smooth_y_ = smooth_y_ * (1.0f - smoothing_factor_) + raw_y * smoothing_factor_;

    if (!tracking_initialized_) {
        last_x_ = smooth_x_;
        last_y_ = smooth_y_;
        tracking_initialized_ = true;
        return;
    }

    float dx = (smooth_x_ - last_x_) * kCursorSensitivity * 100.0f;
    float dy = (smooth_y_ - last_y_) * kCursorSensitivity * 100.0f;

    last_x_ = smooth_x_;
    last_y_ = smooth_y_;

    if (fabsf(dx) > 0.5f || fabsf(dy) > 0.5f) {
        input_->InjectMouseMove(static_cast<int>(dx), static_cast<int>(dy));
    }
}

void Orchestrator::ProcessClick() {
    input_->InjectMouseClick(true, false);
}

}
