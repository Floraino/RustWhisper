#include "whisper.h"

#include <cmath>
#include <cstdio>
#include <filesystem>
#include <fcntl.h>
#include <io.h>
#include <memory>
#include <string>
#include <vector>

static bool send(uint32_t size, const char *text = nullptr) {
    return fwrite(&size, sizeof size, 1, stdout) == 1 &&
           (!text || fwrite(text, 1, size, stdout) == size) && fflush(stdout) == 0;
}

int wmain(int argc, wchar_t **argv) {
    if (argc != 2 || _setmode(_fileno(stdin), _O_BINARY) < 0 ||
        _setmode(_fileno(stdout), _O_BINARY) < 0) return 1;

    // Only load backends next to the executable, never from a document's folder.
    _putenv_s("GGML_BACKEND_PATH", "");
    auto runtime = std::filesystem::absolute(argv[0]).parent_path().u8string();
    whisper_log_set([](ggml_log_level, const char *, void *) {}, nullptr);
    ggml_backend_load_all_from_path(runtime.c_str());

    auto model = std::filesystem::path(argv[1]).u8string();
    auto config = whisper_context_default_params();
    config.use_gpu = true;
    config.flash_attn = true;
    std::unique_ptr<whisper_context, decltype(&whisper_free)> context(
        whisper_init_from_file_with_params(model.c_str(), config), whisper_free);
    if (!context || !send(1)) return 1;
    auto params = whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
    params.greedy.best_of = 1;
    params.language = "pt";
    params.no_context = true;
    params.no_timestamps = true;
    params.temperature_inc = 0;
    params.print_realtime = params.print_progress = params.print_timestamps = false;

    for (;;) {
        uint32_t count;
        const auto bytes = fread(&count, 1, sizeof count, stdin);
        if (bytes == 0 && feof(stdin)) return 0;
        if (bytes != sizeof count || count == 0 || count > 9'600'000) return 1;

        std::vector<float> samples(count);
        if (fread(samples.data(), sizeof(float), count, stdin) != count) return 1;
        for (auto sample : samples) {
            if (!std::isfinite(sample)) return 1;
        }
        auto *ctx = context.get();
        if (whisper_full(ctx, params, samples.data(), static_cast<int>(count)) != 0) return 1;
        std::string text;
        for (int i = 0; i < whisper_full_n_segments(ctx); ++i) {
            text += whisper_full_get_segment_text(ctx, i);
        }
        if (text.size() > UINT32_MAX || !send(static_cast<uint32_t>(text.size()), text.data())) return 1;
    }
}
