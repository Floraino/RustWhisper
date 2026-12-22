#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <fcntl.h>
#include <io.h>
#else
#include <CoreFoundation/CoreFoundation.h>
#endif
#include "whisper.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <filesystem>
#include <memory>
#include <string>
#include <vector>

static bool send(uint32_t size, const char *text = nullptr) {
    return fwrite(&size, sizeof size, 1, stdout) == 1 &&
           (!text || fwrite(text, 1, size, stdout) == size) && fflush(stdout) == 0;
}

static bool valid_hints(const std::string &hints) {
    if (hints.find('\0') != std::string::npos || std::count(hints.begin(), hints.end(), ',') >= 100) return false;
#ifdef _WIN32
    const auto units = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, hints.data(),
                                            static_cast<int>(hints.size()), nullptr, 0);
#else
    auto text = CFStringCreateWithBytes(nullptr, reinterpret_cast<const UInt8 *>(hints.data()),
                                        hints.size(), kCFStringEncodingUTF8, false);
    if (!text) return false;
    const auto units = CFStringGetLength(text);
    CFRelease(text);
#endif
    return units > 0 && units <= 550;
}

#ifdef _WIN32
int wmain(int argc, wchar_t **argv) {
    if (argc < 2 || argc > 3 || _setmode(_fileno(stdin), _O_BINARY) < 0 ||
        _setmode(_fileno(stdout), _O_BINARY) < 0) return 1;

    // Only load backends next to the executable, never from a document's folder.
    _putenv_s("GGML_BACKEND_PATH", "");
    auto runtime = std::filesystem::absolute(argv[0]).parent_path().u8string();
    whisper_log_set([](ggml_log_level, const char *, void *) {}, nullptr);
    ggml_backend_load_all_from_path(runtime.c_str());
#else
int main(int argc, char **argv) {
    if (argc < 2 || argc > 3) return 1;
    whisper_log_set([](ggml_log_level, const char *, void *) {}, nullptr);
    // O pacote do Mac traz o Metal embutido, sem procurar bibliotecas no diretório atual.
    if (!ggml_backend_dev_by_type(GGML_BACKEND_DEVICE_TYPE_GPU)) return 1;
#endif

    auto model = std::filesystem::path(argv[1]).u8string();
    auto config = whisper_context_default_params();
    config.use_gpu = true;
    config.flash_attn = true;
    std::unique_ptr<whisper_context, decltype(&whisper_free)> context(
        whisper_init_from_file_with_params(model.c_str(), config), whisper_free);
    if (!context || !send(1)) return 1;
    auto params = whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
    params.greedy.best_of = 1;
    const auto language = argc == 3 ? std::filesystem::path(argv[2]).u8string() : std::string("pt");
    params.language = language.c_str();
    params.no_context = true;
    params.no_timestamps = true;
    params.temperature_inc = 0;
    params.print_realtime = params.print_progress = params.print_timestamps = false;

    for (;;) {
        uint32_t count;
        const auto bytes = fread(&count, 1, sizeof count, stdin);
        if (bytes == 0 && feof(stdin)) return 0;
        if (bytes != sizeof count) return 1;
        const bool has_hints = (count & 0x80000000u) != 0;
        count &= 0x7fffffffu;
        if (count == 0 || count > 9'600'000) return 1;

        // A fresh copy keeps the next request independent, including a retry without hints.
        auto options = params;
        std::string hints;
        if (has_hints) {
            uint32_t size;
            if (fread(&size, sizeof size, 1, stdin) != 1 || size == 0 || size > 550 * 3) return 1;
            hints.resize(size);
            if (fread(hints.data(), 1, size, stdin) != size || !valid_hints(hints)) return 1;
            options.initial_prompt = hints.c_str();
        }

        std::vector<float> samples(count);
        if (fread(samples.data(), sizeof(float), count, stdin) != count) return 1;
        for (auto sample : samples) {
            if (!std::isfinite(sample)) return 1;
        }
        auto *ctx = context.get();
        if (whisper_full(ctx, options, samples.data(), static_cast<int>(count)) != 0) return 1;
        std::string text;
        for (int i = 0; i < whisper_full_n_segments(ctx); ++i) {
            text += whisper_full_get_segment_text(ctx, i);
        }
        if (text.size() > UINT32_MAX || !send(static_cast<uint32_t>(text.size()), text.data())) return 1;
    }
}
