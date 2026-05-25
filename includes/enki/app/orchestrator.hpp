/**
 * @file orchestrator.hpp
 * @brief Enki vision-to-input pipeline orchestrator.
 */

#ifndef ENKI_APP_ORCHESTRATOR_HPP
#define ENKI_APP_ORCHESTRATOR_HPP

#include "../providers/ivision_provider.hpp"
#include "../providers/iinput_provider.hpp"

namespace enki {

/**
 * @brief Orchestrates the vision-to-input pipeline.
 *
 * Coordinates vision inference and synthetic input injection.
 * The vision provider owns the camera capture internally.
 * Processes hand gestures to generate mouse movement and click events.
 *
 * @note Runs on main thread. Consider async workers for production.
 */
class Orchestrator {
public:
    /**
     * @brief Construct orchestrator with provider dependencies.
     * @param vision Vision inference provider instance (owns camera capture).
     * @param input Synthetic input provider instance.
     */
    Orchestrator(
        std::unique_ptr<IVisionProvider> vision,
        std::unique_ptr<IInputProvider> input
    );

    /**
     * @brief Initialize all providers.
     * @return true if all providers initialized successfully.
     */
    bool Initialize();

    /**
     * @brief Run the main processing loop.
     * @note Blocks until shutdown signal received.
     */
    void Run();

    /**
     * @brief Shutdown all providers and cleanup resources.
     */
    void Shutdown();

private:
    /**
     * @brief Process gesture data from frame packet.
     * @param packet Frame packet from vision provider.
     */
    void ProcessGesture(const FramePacket& packet);

    /**
     * @brief Convert hand landmarks to mouse movement.
     * @param hand Hand landmark data.
     */
    void ProcessMouseMove(const HandLandmarks& hand);

    /**
     * @brief Inject synthetic mouse click.
     */
    void ProcessClick();

    /**
     * @brief Reset tracking state.
     */
    void ResetTracking();

    /**
     * @brief Handle idle timeout event.
     */
    void OnIdleTimeout();

    std::unique_ptr<IVisionProvider> vision_;
    std::unique_ptr<IInputProvider> input_;

    bool running_ = false;
    bool initialized_ = false;

    int idle_timeout_seconds_ = 30;
    int idle_counter_ = 0;
    uint64_t click_debounce_ms_ = 300;
    uint64_t last_click_time_ = 0;
    float smooth_x_ = 0.0f;
    float smooth_y_ = 0.0f;
    float last_x_ = 0.0f;
    float last_y_ = 0.0f;
    bool tracking_initialized_ = false;
    float smoothing_factor_ = 0.3f;
};

}

#endif
