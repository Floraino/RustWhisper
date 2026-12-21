# 0014 — Mac com Apple Silicon

Aceita em 21/12/2026. A partir do macOS 14.2, compartilhar a interface egui e as regras em Rust. Usar APIs do sistema para áudio, teclado, foco, janelas e cofre. Compilar o mesmo whisper.cpp com Metal. Guardar dados em Application Support do usuário, separados do pacote pessoal. Não incluir segredos ou modelos no backup.

Referência OpenWhispr conferida no GitHub em 34ff0ff1. O [atalho](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/utils/hotkeys.ts#L197-L205) usa Globo/Fn. O [conflito com o sistema](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/resources/macos-globe-listener.swift#L57-L64) deve ser resolvido pelo usuário nas preferências do teclado. Manter a codificação de atalhos do arquivo da fase 13. A tecla especial equivale a Ctrl direito no Windows e Globo no Mac. Combinações compatíveis preservam as teclas.

Como na [detecção](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/resources/macos-mic-listener.swift), observar atividade de outros processos. A [captura do sistema](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/resources/macos-audio-tap.swift) requer confirmação e autorização próprias. Não ativar serviços externos para contornar uma falha local.

## Ajustes da implementação

- Usar o formato existente do backup. F21 a F24 são válidos no Windows e não têm mapeamento físico no adaptador Mac. Somente nesse caso restaurar o padrão Globo/Fn. Aceitar um toque isolado ao soltar. Ao combinar Fn com outra tecla, ignorar o toque ou cancelar o ditado de segurar.
- Escrever pela seleção editável de Acessibilidade, sem substituir a área de transferência. Se a verificação de foco ou de inserção falhar, orientar a cópia pelo histórico. Exigir nova confirmação do foco antes do Enter.
- Na reunião, pedir o microfone antes de abrir o áudio da saída e só então começar a receber amostras do microfone. Usar o primeiro fluxo da saída escolhida. Seguir a [API de captura da Apple](https://developer.apple.com/documentation/coreaudio/capturing-system-audio-with-core-audio-taps) e a [checagem de autorização do Chromium](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/media/audio/mac/catap_audio_input_stream.mm). Silêncio não comprova permissão.
- Guardar credenciais via [Keychain Services](https://developer.apple.com/documentation/security/keychain-services) com as mesmas validações de entrada dos provedores e nomes separados para testes. O Ollama usa uma porta privada e um grupo de processos próprio. Encerrar o grupo ao sair normalmente ou falhar uma requisição. Uma queda forçada pode impedir a limpeza.
- O PC de desenvolvimento não tem o SDK da Apple. Distribuir internamente um ZIP de fontes com instalador Python, teste de integridade e assinatura local. Só declarar entrega validada no Mac após o teste físico.
