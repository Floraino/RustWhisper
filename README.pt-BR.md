# RustWhisper

Transcrição global por voz para o Windows, em português e outros idiomas. Você aperta um atalho em qualquer aplicativo, fala, e o texto aparece onde está escrevendo. O reconhecimento da voz roda no seu computador, sem conta e sem mensalidade.

**[Baixar para Windows](https://github.com/Floraino/RustWhisper/releases/latest)** · [English](README.md) · [Guia de uso](docs/GUIA.md) · [Versão para Mac](MACOS.md)

## O que ele faz

- **Ditado em qualquer aplicativo.** Atalho global para alternar ou segurar, bolinha flutuante com prévia ao vivo e revisão antes de colar. A bolinha mostra o ícone do programa em uso. Se você troca de janela enquanto fala, o texto volta para onde começou.
- **Vários idiomas.** Escolha o idioma da fala ou deixe o aplicativo detectar. Português e inglês foram testados com amostras de voz. Os outros são aceitos pelos modelos, mas a precisão ainda não foi conferida aqui.
- **Dicionário e atalhos de voz.** Ensine nomes, corrija trocas frequentes e insira textos prontos, com data e hora.
- **Histórico e estatísticas.** Busca sem depender de acentos, palavras ditadas, velocidade, calendário e tempo economizado estimado.
- **Notas.** Pastas, Markdown, tarefas e ditado direto no editor.
- **Arquivos e links.** Transcreve áudio, vídeo, links diretos e vídeos públicos do YouTube, com horários.
- **Reuniões.** Grava o microfone e o som do computador depois da sua confirmação, transcreve durante a chamada e separa as vozes.
- **Tom por aplicativo.** Texto formal no e-mail, casual no WhatsApp e sem alteração no editor de código. Só em português do Brasil.
- **Modo Dev.** Transforma um pedido falado num prompt mais claro para Claude, ChatGPT, Codex, Cursor, T3 Code, VS Code ou outro app e página que você acrescentar. Você edita a mensagem e desmarca sugestões antes de enviar. Traz mil palavras com exemplos e pesquisa. Só no Windows e em português, desligado no início.
- **Resumos e chat com fontes.** Pergunte sobre suas notas, ditados e reuniões e veja de onde veio a resposta.
- **Backup com senha.** Leve seus dados para outro computador.

Tom, resumos e chat usam IA pela internet. Começam desligados e precisam de uma chave sua da Groq, OpenAI ou OpenRouter. O Modo Dev pode usar a mesma chave ou funcionar sem internet, com a lista do aplicativo. Com a IA autorizada, cada pedido falado vai ao serviço antes da sua conferência e pode custar. Todo o resto funciona sem chave.

## Privacidade

- O áudio e os textos ficam no computador por padrão. Nada é enviado sem você ativar e autorizar.
- O RustWhisper não tem servidor próprio nem conta. As chaves ficam no cofre do sistema.
- O microfone só liga por ação sua. Para sugerir uma reunião, o aplicativo observa se outro programa está usando o microfone, sem ouvir o som.

## Requisitos

| | Windows 10 ou 11 de 64 bits | Placa NVIDIA |
|---|---|---|
| Ditado com Nemotron | Sim | Não precisa |
| Reuniões, arquivos e links com Whisper | Sim | Necessária |

Num PC com RTX 5060 Ti, o aplicativo usou 57 MB de RAM, o Nemotron 169 MB e o Whisper 299 MB. Sem placa de vídeo, o consumo de RAM é maior e ainda não foi medido.

## Instalar no Windows

1. Baixe `RustWhisper-Setup-0.19.0.exe` na [página de versões](https://github.com/Floraino/RustWhisper/releases/latest) e abra. Não precisa de administrador.
2. O arquivo ainda não tem assinatura digital. Se o Windows mostrar um aviso, confira se o SHA-256 é igual ao da página de versões e escolha **Mais informações → Executar assim mesmo**.
3. Escolha os componentes. O ditado baixa cerca de 560 MB. O Whisper baixa mais 1,3 GB e só aparece com placa NVIDIA.
4. Coloque o cursor num campo de texto, use **Ctrl + Alt + F9**, fale e use o atalho de novo.

Para atualizar, saia do aplicativo pela bandeja e abra o instalador novo. Seus dados são mantidos. Desinstalar remove o programa e os modelos, mas deixa histórico, notas e backups em `%LOCALAPPDATA%\RustWhisper`. As chaves continuam no cofre do sistema.

A versão para Mac com Apple Silicon está no código e ainda não foi testada num aparelho. Veja [MACOS.md](MACOS.md).

## Compilar

Requer Rust, Visual Studio Build Tools 2022, CMake e Python 3.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
cargo test
cargo build --release
```

Para gerar o instalador, instale também o Inno Setup 6.7.3, prepare os motores com os scripts de `scripts` e execute `scripts/build_installer.ps1`. O [escopo](docs/ESCOPO.md) e as [decisões](docs/decisions) explicam como o projeto foi construído.

## Licença e créditos

Código sob a [licença MIT](LICENSE). A interface é adaptada do [OpenWhispr](https://github.com/OpenWhispr/openwhispr), também MIT. O reconhecimento usa [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) e o modelo Nemotron da NVIDIA. A lista completa está em [TERCEIROS.txt](installer/TERCEIROS.txt).
