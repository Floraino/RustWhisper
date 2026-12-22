# RustWhisper

Global voice transcription for Windows. Press a shortcut in any app, speak, and the text appears where you are typing. Speech recognition runs on your own computer, with no account and no subscription.

**[Download for Windows](https://github.com/Floraino/RustWhisper/releases/latest)** · [Português](README.pt-BR.md) · [User guide (Portuguese)](docs/GUIA.md) · [Mac version (Portuguese)](MACOS.md)

> **Language:** RustWhisper currently transcribes Brazilian Portuguese, and its interface is in Portuguese. "Global" means it works across the whole system, not that it recognizes every language.

## Features

- **Global transcription.** One system-wide shortcut, in toggle or hold mode. A floating bubble shows a live preview, and you can review the text before pasting. If you switch windows, the text is not inserted in the wrong place.
- **Dictionary and voice snippets.** Teach it names, fix frequent mistakes and insert ready-made text with the date and time.
- **History and statistics.** Accent-insensitive search, words dictated, speed, calendar and estimated time saved.
- **Notes.** Folders, Markdown, tasks and dictation right in the editor.
- **Files and links.** Transcribes audio, video, direct links and public YouTube videos, with timestamps.
- **Meetings.** Records your microphone and computer audio after you confirm, transcribes during the call and separates speakers.
- **Tone per app.** Formal in email, casual in WhatsApp, untouched in code editors.
- **Summaries and chat with sources.** Ask about your notes, dictations and meetings, and see where each answer came from.
- **Password-protected backup.** Move your data to another computer.

Tone, summaries and chat use online AI. They are off by default and need your own Groq, OpenAI or OpenRouter key. Everything else works without a key.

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

1. Download `RustWhisper-Setup-0.16.0.exe` from the [releases page](https://github.com/Floraino/RustWhisper/releases/latest) and open it. No administrator rights needed.
2. The installer is not digitally signed yet. If Windows shows a warning, check that the SHA-256 matches the one on the releases page, then choose **More info → Run anyway**.
3. Choose the components. Dictation downloads about 560 MB. Whisper downloads another 1.3 GB and is only offered with an NVIDIA card.
4. Place the cursor in a text field, press **Ctrl + Alt + F9**, speak, and press it again.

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
