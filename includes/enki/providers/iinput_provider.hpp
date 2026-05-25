/**
 * @file iinput_provider.hpp
 * @brief Input provider interface.
 */

#ifndef ENKI_PROVIDERS_IINPUT_PROVIDER_HPP
#define ENKI_PROVIDERS_IINPUT_PROVIDER_HPP

#include "../common/errors.hpp"
#include <memory>

namespace enki {

/**
 * @brief Input provider interface.
 *
 * Implement this to support different input backends (libuinput, uinput, etc.).
 */
class IInputProvider {
public:
    virtual ~IInputProvider() = default;

    /**
     * @brief Inject relative mouse movement.
     * @param delta_x Movement in pixels.
     * @param delta_y Movement in pixels.
     * @return Error code.
     */
    virtual ErrorCode InjectMouseMove(int delta_x, int delta_y) = 0;

    /**
     * @brief Inject mouse click event.
     * @param left True for left button.
     * @param right True for right button.
     * @return Error code.
     */
    virtual ErrorCode InjectMouseClick(bool left, bool right) = 0;

    /**
     * @brief Initialize input subsystem.
     * @return true on success.
     */
    virtual bool Initialize() = 0;

    /**
     * @brief Release input resources.
     */
    virtual void Shutdown() = 0;

    /**
     * @brief Check if provider is initialized.
     * @return true if initialized.
     */
    virtual bool IsInitialized() const = 0;
};

}

#endif
