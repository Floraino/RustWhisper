# RustWhisper

A prévia 0.2.0 para Windows 11 reúne as fases 01 a 04. O reconhecimento é local e em português. Use a bolinha ou o atalho para iniciar. A fala ambiente sozinha não liga o microfone.

## Primeiro teste

1. Abra `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. O **X** do painel deixa a bolinha ativa. Um clique direito na bolinha reabre o painel. Para encerrar, clique com o botão direito no ícone da bandeja e escolha **Sair**.
2. Abra uma linha em branco no Bloco de Notas. Use **Ctrl + Alt + F9**, solte as teclas e diga “A reunião começa amanhã às nove horas”. As ondas indicam o nível do microfone. A primeira prévia pode demorar um pouco mais, pois o modelo precisa carregar.
3. Use o mesmo atalho para parar. Confira se o texto aparece uma vez, sem Enter. A prévia mostra trechos recentes, pode mudar e cede lugar ao resultado do áudio completo ao finalizar.
4. Com o cursor no Bloco de Notas, clique na bolinha para ditar. O quadrado **Parar e revisar** interrompe o microfone. Role sobre a revisão para ler um texto longo. Use **Colar** para inserir só o texto ou **Enviar ↵** para inserir e pressionar Enter. Em conversas, Enter pode disparar a mensagem. Em terminais, pode executar um comando. Faça o primeiro teste só no Bloco de Notas.
5. Experimente o **X** da bolinha para descartar e confirme que os totais não mudaram. A seta para baixo recolhe o controle sem parar a gravação. Clique no disco para expandir. Os dois quadrados sobrepostos copiam o ditado. O visto na revisão salva no histórico.
6. Teste mudar de janela enquanto fala. Ao detectar a mudança, o aplicativo bloqueia a inserção. Use **Copiar** para recuperar o texto. O botão do painel inicia sem destino externo. Com o painel em foco, Esc cancela o ditado.
7. Em **Preferências**, use **Alterar atalho**, pressione a combinação e teste **Alternar** ou **Segurar**. Neste último modo, solte para colar. Escolha um canto ou arraste a bolinha. Confira se o modo, a posição, a tecla e o tema persistem ao sair e abrir novamente.

O modo **Ctrl direito** também pode disparar ao copiar ou colar com essa tecla. Um toque muito curto pode passar despercebido. Prefira o atalho padrão se usa esse Ctrl em combinações. O Windows pode recusar teclas reservadas ou ocupadas.

Alguns editores, campos web da mesma janela, jogos e aplicativos com privilégios de administrador podem não aceitar a inserção ou compartilhar o mesmo controle de foco. Verifique o campo antes de enviar. Ao abrir o painel durante a revisão, o foco muda para o RustWhisper.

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

Use **Sair** na bandeja antes de substituir o executável. O teste de voz artificial requer uma voz pt-BR do Windows e o teste da ponte usa Python 3.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
cargo fmt --check
cargo clippy --release --all-targets -- -D warnings
python -X utf8 native/test_engine.py
.\scripts\bench.ps1
cargo test --release -- --include-ignored
```

Consulte [escopo](docs/ESCOPO.md), [resultados do motor](docs/plan/01-motor/REVIEW.md), [resultados do ditado](docs/plan/02-ditado/REVIEW.md), [prévia ao vivo](docs/plan/03-ao-vivo/REVIEW.md), [novo painel](docs/plan/04-painel/REVIEW.md) e [estado do projeto](docs/plan/STATUS.md).
