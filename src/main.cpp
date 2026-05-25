#include "enki/app/orchestrator.hpp"
#include "enki/factory/provider_factory.hpp"
#include "enki/config/enki_config.hpp"
#include "enki/debug/debug_helpers.hpp"
#include <stdio.h>
#include <signal.h>
#include <atomic>
#include <cstring>

using namespace enki;
using namespace enki::debug;

namespace enki {
    std::atomic<bool> g_running{true};
}

void signal_handler(int) {
    enki::g_running = false;
}

void PrintUsage(const char* prog) {
    printf("Usage: %s [options] [config_file]\n", prog);
    printf("\nOptions:\n");
    printf("  --debug-show      Show camera window\n");
    printf("  --debug-dump     Dump frames to /tmp/enki\n");
    printf("  --capture-only   Only verify camera capture works\n");
    printf("\nEnvironment:\n");
    printf("  ENKI_CAMERA_PROVIDER=mock|v4l2|ccap\n");
    printf("  ENKI_* (see enki_config.hpp)\n");
}

int main(int argc, char* argv[]) {
    signal(SIGINT, signal_handler);
    signal(SIGTERM, signal_handler);

    DebugConfig debug_cfg;
    bool capture_only = false;
    const char* config_file = nullptr;

    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--debug-show") == 0) {
            debug_cfg.show_window = true;
        } else if (strcmp(argv[i], "--debug-dump") == 0) {
            debug_cfg.dump_frames = true;
        } else if (strcmp(argv[i], "--capture-only") == 0) {
            capture_only = true;
        } else if (strcmp(argv[i], "--help") == 0 || strcmp(argv[i], "-h") == 0) {
            PrintUsage(argv[0]);
            return 0;
        } else if (argv[i][0] != '-') {
            config_file = argv[i];
        }
    }

    auto cfg = enki::config::LoadFromEnv();
    if (config_file) {
        cfg = enki::config::LoadFromFile(config_file);
    }

    printf("[ENKI] Enki Vision Pipeline v%s\n", enki::config::kVersion);

    auto camera = enki::ProviderFactory::CreateCameraProvider(cfg.camera_provider);
    auto input = enki::ProviderFactory::CreateInputProvider(cfg.input_provider);

    if (!camera || !input) {
        fprintf(stderr, "[ENKI] Provider creation failed\n");
        return 1;
    }

    if (capture_only) {
        printf("[ENKI] Capture only mode - press Ctrl+C to stop\n");

        if (debug_cfg.show_window || debug_cfg.dump_frames) {
            camera = enki::ProviderFactory::CreateDebugCamera(
                std::move(camera), debug_cfg
            );
        }

        if (!camera->Initialize(cfg.camera_width, cfg.camera_height, cfg.camera_fps)) {
            fprintf(stderr, "[ENKI] Camera init failed\n");
            return 1;
        }

        printf("[ENKI] Camera initialized - %dx%d @ %dfps\n",
               cfg.camera_width, cfg.camera_height, cfg.camera_fps);

        int frame = 0;
        while (enki::g_running && frame < 100) {
            auto result = camera->CaptureFrame();
            if (result.ok) {
                printf("\r[ENKI] Captured frame %d (%dx%d)",
                       frame, result.value().width, result.value().height);
                fflush(stdout);
                frame++;
            }
        }
        printf("\n[ENKI] Capture test done\n");
        camera->Shutdown();
        return 0;
    }

    if (debug_cfg.show_window || debug_cfg.dump_frames) {
        camera = enki::ProviderFactory::CreateDebugCamera(
            std::move(camera), debug_cfg
        );
    }

    auto vision = enki::ProviderFactory::CreateVisionProviderWithCamera(
        cfg.vision_provider, std::move(camera)
    );

    if (!vision) {
        fprintf(stderr, "[ENKI] Vision provider creation failed\n");
        return 1;
    }

    if (!input->Initialize()) {
        fprintf(stderr, "[ENKI] Input init failed\n");
        return 1;
    }

    enki::Orchestrator orch(
        std::move(vision),
        std::move(input)
    );

    if (!orch.Initialize()) {
        fprintf(stderr, "[ENKI] Orchestrator init failed\n");
        return 1;
    }

    printf("[ENKI] Running\n");
    orch.Run();

    printf("[ENKI] Shutting down\n");
    orch.Shutdown();

    return 0;
}
