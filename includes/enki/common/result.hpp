#ifndef ENKI_COMMON_RESULT_HPP
#define ENKI_COMMON_RESULT_HPP

#include "errors.hpp"
#include <new>
#include <utility>

namespace enki {

template<typename T>
struct Result {
    bool ok;
    ErrorCode error;
    union {
        T value_;
    };

    Result() : ok(false), error(ErrorCode::OK) {}

    Result(const Result& other) : ok(other.ok), error(other.error) {
        if (ok) new (&value_) T(other.value_);
    }

    Result(Result&& other) noexcept : ok(other.ok), error(other.error) {
        if (ok) new (&value_) T(std::move(other.value_));
        other.ok = false;
    }

    ~Result() {
        if (ok) value_.~T();
    }

    T& value() { return value_; }
    const T& value() const { return value_; }

    static Result Ok(T&& v) {
        Result r;
        r.ok = true;
        r.error = ErrorCode::OK;
        new (&r.value_) T(std::move(v));
        return r;
    }

    static Result Ok(const T& v) {
        Result r;
        r.ok = true;
        r.error = ErrorCode::OK;
        new (&r.value_) T(v);
        return r;
    }

    static Result Err(ErrorCode e) {
        Result r;
        r.ok = false;
        r.error = e;
        return r;
    }

    explicit operator bool() const { return ok; }
};

}

#endif
