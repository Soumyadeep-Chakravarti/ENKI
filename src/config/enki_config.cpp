#include "enki/config/enki_config.hpp"
#include <cstdlib>
#include <cstring>
#include <fstream>

namespace enki {
namespace config {

namespace {
int GetEnvInt(const char *name, int default_val) {
  if (const char *val = std::getenv(name)) {
    return std::atoi(val);
  }
  return default_val;
}

float GetEnvFloat(const char *name, float default_val) {
  if (const char *val = std::getenv(name)) {
    return std::atof(val);
  }
  return default_val;
}

const char *GetEnvString(const char *name, const char *default_val) {
  if (const char *val = std::getenv(name)) {
    return val;
  }
  return default_val;
}
} // namespace

RuntimeConfig LoadFromEnv() {
  RuntimeConfig cfg;
  cfg.camera_width = GetEnvInt("ENKI_CAMERA_WIDTH", cfg.camera_width);
  cfg.camera_height = GetEnvInt("ENKI_CAMERA_HEIGHT", cfg.camera_height);
  cfg.camera_fps = GetEnvInt("ENKI_CAMERA_FPS", cfg.camera_fps);
  cfg.cursor_sensitivity =
      GetEnvInt("ENKI_CURSOR_SENSITIVITY", cfg.cursor_sensitivity);
  cfg.idle_timeout_seconds =
      GetEnvInt("ENKI_IDLE_TIMEOUT", cfg.idle_timeout_seconds);
  cfg.click_debounce_ms =
      GetEnvInt("ENKI_CLICK_DEBOUNCE_MS", cfg.click_debounce_ms);
  cfg.smoothing_factor =
      GetEnvFloat("ENKI_SMOOTHING_FACTOR", cfg.smoothing_factor);
  cfg.camera_provider =
      GetEnvString("ENKI_CAMERA_PROVIDER", cfg.camera_provider);
  cfg.vision_provider =
      GetEnvString("ENKI_VISION_PROVIDER", cfg.vision_provider);
  cfg.input_provider = GetEnvString("ENKI_INPUT_PROVIDER", cfg.input_provider);
  return cfg;
}

RuntimeConfig LoadFromFile(const char *path) {
  FILE *f = fopen(path, "r");
  if (!f)
    return LoadFromEnv();

  RuntimeConfig cfg = LoadFromEnv();
  char line[256];
  while (fgets(line, sizeof(line), f)) {
    if (line[0] == '#' || line[0] == '\n')
      continue;

    char *eq = strchr(line, '=');
    if (!eq)
      continue;
    *eq = '\0';
    char *key = line;
    char *val = eq + 1;

    // Strip newline
    char *nl = strchr(val, '\n');
    if (nl)
      *nl = '\0';

    if (strcmp(key, "camera_width") == 0)
      cfg.camera_width = atoi(val);
    else if (strcmp(key, "camera_height") == 0)
      cfg.camera_height = atoi(val);
    else if (strcmp(key, "camera_fps") == 0)
      cfg.camera_fps = atoi(val);
    else if (strcmp(key, "cursor_sensitivity") == 0)
      cfg.cursor_sensitivity = atoi(val);
    else if (strcmp(key, "idle_timeout_seconds") == 0)
      cfg.idle_timeout_seconds = atoi(val);
    else if (strcmp(key, "click_debounce_ms") == 0)
      cfg.click_debounce_ms = atoi(val);
    else if (strcmp(key, "smoothing_factor") == 0)
      cfg.smoothing_factor = (float)atof(val);
    else if (strcmp(key, "camera_provider") == 0)
      cfg.camera_provider = strdup(val);
    else if (strcmp(key, "vision_provider") == 0)
      cfg.vision_provider = strdup(val);
    else if (strcmp(key, "input_provider") == 0)
      cfg.input_provider = strdup(val);
  }
  fclose(f);
  return cfg;
}

} // namespace config
} // namespace enki