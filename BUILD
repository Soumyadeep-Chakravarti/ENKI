cc_library(
    name = "interfaces",
    srcs = [],
    hdrs = [
        "includes/enki/common/types.hpp",
        "includes/enki/common/errors.hpp",
        "includes/enki/common/result.hpp",
        "includes/enki/ipc/frame_packet.hpp",
        "includes/enki/ipc/ring_buffer.hpp",
        "includes/enki/providers/ivision_provider.hpp",
        "includes/enki/providers/icamera_provider.hpp",
        "includes/enki/providers/iinput_provider.hpp",
        "includes/enki/providers/mock_vision_provider.hpp",
        "includes/enki/providers/mock_camera_provider.hpp",
        "includes/enki/providers/mock_input_provider.hpp",
        "includes/enki/factory/provider_factory.hpp",
        "includes/enki/app/orchestrator.hpp",
    ],
    includes = ["."],
    visibility = ["//visibility:public"],
)

cc_library(
    name = "core",
    srcs = [
        "src/app/orchestrator.cpp",
        "src/app/ring_buffer.cpp",
        "src/config/enki_config.cpp",
        "src/debug/debug_camera_provider.cpp",
        "src/debug/debug_helpers.cpp",
        "src/factory/provider_factory.cpp",
    ],
    deps = [":interfaces"],
)

cc_binary(
    name = "enki_node",
    srcs = ["src/main.cpp"],
    deps = [":core"],
)