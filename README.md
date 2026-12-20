# RustWhisper

Aplicativo pessoal de ditado local para Windows 11. Esta é a prévia das fases 01 e 02. O reconhecimento foi medido com uma voz artificial pt-BR. A precisão com sua voz e o tempo até o texto aparecer no seu editor dependem do teste manual.

## Primeiro teste

1. Abra `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. Deixe o painel visível ao lado do Bloco de Notas.
2. Clique em uma linha vazia do Bloco de Notas, pressione **Ctrl + Alt + F9** e solte as teclas. Aguarde o painel indicar “Gravando”.
3. Diga “A reunião começa amanhã às nove horas” e use o mesmo atalho para parar. Mantenha o cursor no mesmo campo. Confira a frase, a demora e a contagem no histórico.
4. Repita com uma frase curta. Depois teste mudar de janela no meio da gravação. O app deve guardar o resultado e suspender a inserção se detectar a mudança.
5. Pelo botão **Iniciar ditado**, teste **Cancelar** ou Esc com o painel em foco. O contador deve ficar igual. Um ditado iniciado pelo botão fica disponível para cópia manual.

Se o atalho estiver ocupado, use os botões. Alguns editores, campos web da mesma janela, jogos e aplicativos com privilégios de administrador podem não aceitar a inserção ou compartilhar o mesmo controle de foco. Teste em um documento descartável, longe de campos sensíveis. Se o texto faltar, use **Copiar** no histórico.

## Onde ficam os dados

O programa guarda os textos e os totais diários em `%LOCALAPPDATA%\RustWhisper\history.sqlite3`. A base é local e não tem senha própria. Excluir um texto mantém os totais. A tela lista os 50 registros mais novos. A prévia descarta o áudio após o ditado e limita cada gravação a dez minutos. O motor permanece pronto por cinco minutos de inatividade.

Não há envio à nuvem, cadastro ou cobrança. O teste sintético usa um arquivo independente em `bench\pt.wav`. O OpenWhispr não precisa ser fechado nem ter seus dados importados.

## Compilar e verificar

Na máquina preparada, basta abrir o executável. Para reconstruir em Windows x64, use Rust estável MSVC, ferramentas C++ do Visual Studio 2022, Windows SDK e um driver NVIDIA compatível. O primeiro preparo baixa o [whisper.cpp](https://github.com/ggml-org/whisper.cpp/releases/tag/b5907) e os [pesos do Whisper](https://huggingface.co/ggerganov/whisper.cpp). O script verifica os arquivos antes de usá-los.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
.\scripts\setup.ps1
cargo build --release --locked
Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\release\rustwhisper.exe" -Destination "$env:LOCALAPPDATA\RustWhisper\RustWhisper.exe"
```

Feche a prévia antes de substituir o executável. O teste de voz artificial requer uma voz pt-BR do Windows e o teste da ponte usa Python 3.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
cargo fmt --check
cargo clippy --release --all-targets -- -D warnings
python -X utf8 native/test_engine.py
.\scripts\bench.ps1
cargo test --release -- --include-ignored
```

Consulte [escopo](docs/ESCOPO.md), [resultados do motor](docs/plan/01-motor/REVIEW.md), [resultados do ditado](docs/plan/02-ditado/REVIEW.md) e [estado do projeto](docs/plan/STATUS.md).
