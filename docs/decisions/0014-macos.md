# 0014 — Mac com Apple Silicon

Aceita em 21/12/2026. A partir do macOS 14.2, compartilhar a interface egui e as regras em Rust. Usar APIs do sistema para áudio, teclado, foco, janelas e cofre. Compilar o mesmo whisper.cpp com Metal. Guardar dados em Application Support do usuário, separados do pacote pessoal. Não incluir segredos ou modelos no backup.

Referência OpenWhispr conferida no GitHub em 34ff0ff1. O [atalho](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/utils/hotkeys.ts#L197-L205) usa Globo/Fn. O [conflito com o sistema](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/resources/macos-globe-listener.swift#L57-L64) deve ser resolvido pelo usuário nas preferências do teclado. Manter a codificação de atalhos do arquivo da fase 13. A tecla especial equivale a Ctrl direito no Windows e Globo no Mac. Combinações compatíveis preservam as teclas.

Como na [detecção](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/resources/macos-mic-listener.swift), observar atividade de outros processos. A [captura do sistema](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/resources/macos-audio-tap.swift) requer confirmação e autorização próprias. Não ativar serviços externos para contornar uma falha local.
