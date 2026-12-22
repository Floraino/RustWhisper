#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <fcntl.h>
#include <io.h>

#include <transcribe/parakeet.h>

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <filesystem>
#include <memory>
#include <string>
#include <string_view>
#include <vector>

namespace {

constexpr uint32_t max_samples = 9'600'000;
constexpr uint32_t max_text = 256 * 1024;
constexpr uint32_t error_frame = 0xffffffffu;

#define API_SYMBOLS(X)                         \
    X(transcribe_version)                      \
    X(transcribe_abi_struct_size)              \
    X(transcribe_abi_struct_align)             \
    X(transcribe_log_set)                      \
    X(transcribe_init_backends)                \
    X(transcribe_device_count)                 \
    X(transcribe_device_get)                   \
    X(transcribe_device_info_init)             \
    X(transcribe_device_get_info)              \
    X(transcribe_model_load_params_init)       \
    X(transcribe_open)                         \
    X(transcribe_session_free)                 \
    X(transcribe_run_params_init)              \
    X(transcribe_stream_params_init)           \
    X(transcribe_parakeet_stream_ext_init)     \
    X(transcribe_stream_begin)                 \
    X(transcribe_stream_feed)                  \
    X(transcribe_stream_finalize)              \
    X(transcribe_stream_reset)                 \
    X(transcribe_stream_text_init)             \
    X(transcribe_stream_get_text)              \
    X(transcribe_run)                          \
    X(transcribe_full_text)

struct Api {
#define MEMBER(name) decltype(&::name) name = nullptr;
    API_SYMBOLS(MEMBER)
#undef MEMBER

    bool load(const std::filesystem::path &runtime) {
        // The Whisper installation has different GGML DLLs. Keep both lookup paths separate.
        if (!SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS) ||
            !AddDllDirectory(runtime.c_str()) || _putenv_s("GGML_BACKEND_PATH", "") != 0) {
            return false;
        }
        const auto dll = runtime / L"transcribe.dll";
        const auto module = LoadLibraryExW(dll.c_str(), nullptr,
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
        if (!module) return false;

#define RESOLVE(name)                                                  \
    name = reinterpret_cast<decltype(name)>(GetProcAddress(module, #name)); \
    if (!name) return false;
        API_SYMBOLS(RESOLVE)
#undef RESOLVE

        transcribe_log_set([](transcribe_log_level, const char *, void *) {}, nullptr);
        const auto *version = transcribe_version();
        if (!version || std::string_view(version) != TRANSCRIBE_VERSION) return false;
#define ABI(id, type) check_abi(id, sizeof(type), alignof(type))
        return ABI(TRANSCRIBE_ABI_DEVICE_INFO, struct transcribe_device_info) &&
               ABI(TRANSCRIBE_ABI_MODEL_LOAD_PARAMS, struct transcribe_model_load_params) &&
               ABI(TRANSCRIBE_ABI_RUN_PARAMS, struct transcribe_run_params) &&
               ABI(TRANSCRIBE_ABI_STREAM_PARAMS, struct transcribe_stream_params) &&
               ABI(TRANSCRIBE_ABI_STREAM_TEXT, struct transcribe_stream_text) &&
               transcribe_init_backends(runtime.u8string().c_str()) == TRANSCRIBE_OK;
#undef ABI
    }

    bool check_abi(transcribe_abi_struct id, size_t size, size_t alignment) const {
        return transcribe_abi_struct_size(id) == size && transcribe_abi_struct_align(id) == alignment;
    }

    transcribe_device_t preferred_gpu() const {
        transcribe_device_t selected = nullptr;
        int priority = 0;
        for (int i = 0; i < transcribe_device_count(); ++i) {
            const auto device = transcribe_device_get(i);
            if (!device) continue;
            struct transcribe_device_info info;
            transcribe_device_info_init(&info);
            if (transcribe_device_get_info(device, &info) != TRANSCRIBE_OK ||
                !info.kind || std::string_view(info.kind) != "vulkan") continue;

            int rank = 0;
            if (info.device_type == TRANSCRIBE_DEVICE_TYPE_GPU) {
                rank = (info.description && std::string_view(info.description).find("NVIDIA") !=
                         std::string_view::npos) ? 3 : 2;
            } else if (info.device_type == TRANSCRIBE_DEVICE_TYPE_IGPU) {
                rank = 1;
            }
            if (rank > priority) {
                selected = device;
                priority = rank;
            }
        }
        return selected;
    }
};
#undef API_SYMBOLS

bool send(uint32_t size, const char *text = nullptr) {
    return fwrite(&size, sizeof size, 1, stdout) == 1 &&
           (!text || fwrite(text, 1, size, stdout) == size) && fflush(stdout) == 0;
}

bool send_text(std::string_view text) {
    if (text.size() > max_text) return false;
    if (text.empty()) return send(0);
    if (text.find('\0') != std::string_view::npos ||
        !MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, text.data(),
                             static_cast<int>(text.size()), nullptr, 0)) return false;
    return send(static_cast<uint32_t>(text.size()), text.data());
}

bool send_preview(const Api &api, const struct transcribe_session *session) {
    struct transcribe_stream_text text;
    api.transcribe_stream_text_init(&text);
    if (api.transcribe_stream_get_text(session, &text) != TRANSCRIBE_OK ||
        text.committed_text_bytes > max_text ||
        text.tentative_text_bytes > max_text - text.committed_text_bytes ||
        (text.committed_text_bytes && !text.committed_text) ||
        (text.tentative_text_bytes && !text.tentative_text)) return false;
    std::string combined;
    if (text.committed_text_bytes) combined.append(text.committed_text, text.committed_text_bytes);
    if (text.tentative_text_bytes) combined.append(text.tentative_text, text.tentative_text_bytes);
    return send_text(combined);
}

bool send_final(const Api &api, const struct transcribe_session *session) {
    const auto *text = api.transcribe_full_text(session);
    return text && send_text({text, strnlen_s(text, max_text + 1)});
}

bool read_samples(std::vector<float> &samples, uint32_t limit, bool allow_empty) {
    static_assert(sizeof(float) == 4);
    uint32_t count;
    if (fread(&count, sizeof count, 1, stdin) != 1 || count > limit ||
        (!allow_empty && count == 0)) return false;
    samples.resize(count);
    return (!count || fread(samples.data(), sizeof(float), count, stdin) == count) &&
           std::all_of(samples.begin(), samples.end(), [](float value) {
               return std::isfinite(value) && std::abs(value) <= 1.0f;
           });
}

bool commands(const Api &api, struct transcribe_session *session, const char *language) {
    struct transcribe_run_params run;
    api.transcribe_run_params_init(&run);
    run.language = language;
    run.timestamps = TRANSCRIBE_TIMESTAMPS_NONE;

    struct transcribe_stream_params stream;
    api.transcribe_stream_params_init(&stream);
    struct transcribe_parakeet_stream_ext family;
    api.transcribe_parakeet_stream_ext_init(&family);
    family.att_context_right = 13;
    stream.family = &family.ext;

    bool active = false;
    uint32_t fed = 0;
    std::vector<float> samples;
    for (;;) {
        uint32_t opcode;
        const size_t size = fread(&opcode, 1, sizeof opcode, stdin);
        if (size == 0 && feof(stdin) && !ferror(stdin)) return true;
        if (size != sizeof opcode) return false;

        switch (opcode) {
        case 1: // BEGIN
            if (active || api.transcribe_stream_begin(session, &run, &stream) != TRANSCRIBE_OK ||
                !send(0)) return false;
            active = true;
            fed = 0;
            break;

        case 2: // FEED
        case 3: // FINISH
            if (!active || !read_samples(samples, max_samples - fed, opcode == 3)) return false;
            if (!samples.empty() && api.transcribe_stream_feed(
                session, samples.data(), static_cast<int>(samples.size()), nullptr) != TRANSCRIBE_OK) {
                return false;
            }
            fed += static_cast<uint32_t>(samples.size());
            if (opcode == 2) {
                if (!send_preview(api, session)) return false;
            } else {
                if (fed == 0) {
                    api.transcribe_stream_reset(session);
                    if (!send(0)) return false;
                } else if (api.transcribe_stream_finalize(session, nullptr) != TRANSCRIBE_OK ||
                           !send_final(api, session)) {
                    return false;
                }
                active = false;
            }
            break;

        case 4: // RESET
            api.transcribe_stream_reset(session);
            active = false;
            fed = 0;
            if (!send(0)) return false;
            break;

        case 5: // BATCH
            if (active || !read_samples(samples, max_samples, false) ||
                api.transcribe_run(session, samples.data(), static_cast<int>(samples.size()), &run) !=
                    TRANSCRIBE_OK ||
                !send_final(api, session)) return false;
            break;

        default:
            return false;
        }
    }
}

int fail() {
    send(error_frame);
    return 1;
}

} // namespace

int wmain(int argc, wchar_t **argv) try {
    if (argc < 2 || argc > 3 || _setmode(_fileno(stdin), _O_BINARY) < 0 ||
        _setmode(_fileno(stdout), _O_BINARY) < 0) return 1;

    std::wstring image(32768, L'\0');
    const auto len = GetModuleFileNameW(nullptr, image.data(), static_cast<DWORD>(image.size()));
    if (len == 0 || len >= image.size()) return 1;
    image.resize(len);

    Api api;
    if (!api.load(std::filesystem::path(image).parent_path())) return 1;
    const auto model = std::filesystem::path(argv[1]).u8string();

    struct transcribe_model_load_params load;
    api.transcribe_model_load_params_init(&load);
    load.device = api.preferred_gpu();
    load.backend = load.device ? TRANSCRIBE_BACKEND_VULKAN : TRANSCRIBE_BACKEND_CPU;
    struct transcribe_session *raw = nullptr;
    auto status = api.transcribe_open(model.c_str(), &load, nullptr, &raw);
    if (load.device && (status == TRANSCRIBE_ERR_BACKEND || status == TRANSCRIBE_ERR_OOM)) {
        load.device = nullptr;
        load.backend = TRANSCRIBE_BACKEND_CPU;
        status = api.transcribe_open(model.c_str(), &load, nullptr, &raw);
    }

    std::unique_ptr<struct transcribe_session, decltype(api.transcribe_session_free)>
        session(raw, api.transcribe_session_free);
    if (status != TRANSCRIBE_OK || !session) return fail();
    if (!send(1)) return 1;
    const auto language = argc == 3 ? std::filesystem::path(argv[2]).u8string() : std::string("pt-BR");
    return commands(api, session.get(), language.c_str()) ? 0 : fail();
} catch (...) {
    return fail();
}
