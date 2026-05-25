/**
 * @file mock_input_provider.hpp
 * @brief Mock input provider for testing.
 */

#ifndef ENKI_PROVIDERS_MOCK_INPUT_PROVIDER_HPP
#define ENKI_PROVIDERS_MOCK_INPUT_PROVIDER_HPP

#include "../providers/iinput_provider.hpp"
#include <iostream>

namespace enki {

/**
 * @brief Mock input provider - logs to stdout instead of injecting.
 *
 * Use for development and testing without uinput permissions.
 */
class MockInputProvider : public IInputProvider {
public:
    MockInputProvider() = default;

    /**
     * @brief Log mouse movement.
     * @return ErrorCode::OK.
     */
    ErrorCode InjectMouseMove(int delta_x, int delta_y) override;

    /**
     * @brief Log mouse click.
     * @return ErrorCode::OK.
     */
    ErrorCode InjectMouseClick(bool left, bool right) override;

    /**
     * @brief Mark as initialized.
     * @return true.
     */
    bool Initialize() override;

    /**
     * @brief Mark as uninitialized.
     */
    void Shutdown() override;

    /**
     * @brief Check initialization state.
     * @return initialization state.
     */
    bool IsInitialized() const override;

private:
    bool initialized_ = false;
};

ErrorCode MockInputProvider::InjectMouseMove(int delta_x, int delta_y) {
    if (!initialized_) {
        return ErrorCode::PROVIDER_NOT_INITIALIZED;
    }
    std::cout << "[MOCK INPUT] Mouse move: dx=" << delta_x << ", dy=" << delta_y << "\n";
    return ErrorCode::OK;
}

ErrorCode MockInputProvider::InjectMouseClick(bool left, bool right) {
    if (!initialized_) {
        return ErrorCode::PROVIDER_NOT_INITIALIZED;
    }
    std::cout << "[MOCK INPUT] Click: left=" << left << ", right=" << right << "\n";
    return ErrorCode::OK;
}

bool MockInputProvider::Initialize() {
    initialized_ = true;
    std::cout << "[MOCK INPUT] Initialized\n";
    return true;
}

void MockInputProvider::Shutdown() {
    initialized_ = false;
}

bool MockInputProvider::IsInitialized() const {
    return initialized_;
}

}

#endif
