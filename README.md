# RustWhisper

Global voice transcription for Windows. Press a shortcut in any app, speak, and the text appears where you are typing. Speech recognition runs on your own computer, with no account and no subscription.

**[Download for Windows](https://github.com/Floraino/RustWhisper/releases/latest)** · [Português](README.pt-BR.md) · [User guide (Portuguese)](docs/GUIA.md) · [Mac version (Portuguese)](MACOS.md)

> **Languages:** transcribes 23 languages written in the Latin and Cyrillic alphabets, or detects the language automatically. The interface is in Brazilian Portuguese for now.

## Features

- **Global transcription.** One system-wide shortcut, in toggle or hold mode. A floating bubble shows the icon of the app you are using and a live preview, and you can review the text before pasting. If you switch windows while speaking, the text goes back to where you started.
- **23 spoken languages.** Bulgarian, Croatian, Czech, Danish, Dutch, English, Estonian, Finnish, French, German, Hungarian, Italian, Norwegian, Polish, Portuguese, Romanian, Russian, Slovak, Spanish, Swedish, Turkish, Ukrainian and Vietnamese, plus automatic detection. English and Portuguese have been tested with speech samples. The others are supported by the models but have not been checked for accuracy here.
- **Dictionary and voice snippets.** Teach it names, fix frequent mistakes and insert ready-made text with the date and time.
- **History and statistics.** Accent-insensitive search, words dictated, speed, calendar and estimated time saved.
- **Notes.** Folders, Markdown, tasks and dictation right in the editor.
- **Files and links.** Transcribes audio, video, direct links and public YouTube videos, with timestamps.
- **Meetings.** Records your microphone and computer audio after you confirm, transcribes during the call and separates speakers.
- **Tone per app.** Formal in email, casual in WhatsApp, untouched in code editors. Brazilian Portuguese only.
- **Dev Mode (Modo Dev).** Turns a spoken request into a clearer prompt for Claude, ChatGPT, Codex, Cursor, T3 Code, VS Code or any app and page you add. You edit the message and uncheck suggestions before anything is pasted. Includes a searchable list of 1,000 words with examples. Windows only, Portuguese only, off by default.
- **Summaries and chat with sources.** Ask about your notes, dictations and meetings, and see where each answer came from.
- **Password-protected backup.** Move your data to another computer.

Tone, summaries and chat use online AI. They are off by default and need your own Groq, OpenAI or OpenRouter key. Dev Mode can use the same key, or work offline with its built-in list. With AI authorized, each spoken request goes to your provider before you review it and may cost money. Everything else works without a key.

Some apps, such as games and programs running as administrator, may not accept inserted text. You can always copy it instead.

## Privacy

- Audio and text stay on your computer by default. Nothing is sent unless you turn it on and authorize it.
- RustWhisper has no server and no accounts. Keys are stored in the system credential vault.
- The microphone only turns on when you act. To suggest recording a meeting, the app checks whether another program is using the microphone, without listening.

## Requirements

| | 64-bit Windows 10 or 11 | NVIDIA graphics card |
|---|---|---|
| Dictation with Nemotron | Required | Not needed |
| Meetings, files and links with Whisper | Required | Required |

On a PC with an RTX 5060 Ti, the app used 57 MB of RAM, Nemotron 169 MB and Whisper 299 MB. Without a graphics card, RAM use is higher and has not been measured yet.

## Install on Windows

1. Download `RustWhisper-Setup-0.19.0.exe` from the [releases page](https://github.com/Floraino/RustWhisper/releases/latest) and open it. No administrator rights needed.
2. The installer is not digitally signed yet. If Windows shows a warning, check that the SHA-256 matches the one on the releases page, then choose **More info → Run anyway**.
3. Choose the components. Dictation downloads about 560 MB. Whisper downloads another 1.3 GB and is only offered with an NVIDIA card.
4. Open **Configurações → Voz → Idioma da fala** (Settings → Voice → Spoken language) and pick your language. It starts in Brazilian Portuguese.
5. Place the cursor in a text field, press **Ctrl + Alt + F9**, speak, and press it again.

To update, exit the app from the tray and open the new installer. Your data is kept. Uninstalling removes the program and models but leaves your history, notes and backups in `%LOCALAPPDATA%\RustWhisper`. Keys stay in the credential vault.

The Apple Silicon Mac version is available as source code and has not been tested on a real device yet. See [MACOS.md](MACOS.md).

## Build

Requires Rust, Visual Studio Build Tools 2022, CMake and Python 3.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
cargo test
cargo build --release
```

To build the installer, also install Inno Setup 6.7.3, prepare the engines with the scripts in `scripts` and run `scripts/build_installer.ps1`. The [scope](docs/ESCOPO.md) and [decision records](docs/decisions), in Portuguese, explain how the project was built.

## License and credits

Released under the [MIT license](LICENSE). The interface is adapted from [OpenWhispr](https://github.com/OpenWhispr/openwhispr), also MIT. Recognition uses [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) and NVIDIA's Nemotron model. The full list is in [TERCEIROS.txt](installer/TERCEIROS.txt).
