cmake_minimum_required(VERSION 3.14)
project(ENKI VERSION 0.1.0 LANGUAGES CXX C)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# ── FetchContent: ccap ──────────────────────────────────────────────
include(FetchContent)
FetchContent_Declare(
    ccap
    GIT_REPOSITORY https://github.com/wysaid/CameraCapture.git
    GIT_TAG        v1.7.2
)
FetchContent_MakeAvailable(ccap)

# ── OpenCV ──────────────────────────────────────────────────────────
find_package(OpenCV REQUIRED)
add_definitions(-DENABLE_OPENCV)

# ── ENKI Sources ────────────────────────────────────────────────────
set(ENKI_SOURCES
    src/main.cpp
    src/app/orchestrator.cpp
    src/app/ring_buffer.cpp
    src/factory/provider_factory.cpp
    src/config/enki_config.cpp
    src/debug/debug_helpers.cpp
    src/debug/debug_camera_provider.cpp
    src/providers/v4l2_camera_provider.cpp
    src/providers/ccap_camera_provider.cpp
)

# ── Executable ──────────────────────────────────────────────────────
add_executable(codex ${ENKI_SOURCES})

target_include_directories(codex PRIVATE
    includes
    ${ccap_SOURCE_DIR}/include
)

target_link_libraries(codex PRIVATE
    ccap
    ${OpenCV_LIBS}
    pthread
)
