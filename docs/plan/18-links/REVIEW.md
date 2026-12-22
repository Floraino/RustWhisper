# 18 — Verificação de links em Notas

Em [Notas → Transcrever link](../../../README.md#transcrever-links-em-notas), o RustWhisper recebe um endereço HTTPS direto ou um vídeo público do YouTube e usa o Whisper local para criar a nota com horários.

| Critério do [SPEC](SPEC.md) | Resultado |
|---|---|
| Um link de mídia por vez | Testes cobriram links diretos, endereços de vídeo individuais, normalização sem parâmetros de rastreamento, rejeição de links locais, credenciais, portas alternativas e playlists. O WAV sintético do [Hound](https://github.com/ruuda/hound/blob/master/testsamples/pcmwaveformat-16bit-44100Hz-mono.wav) foi baixado por HTTPS com as quatro amostras esperadas. |
| Baixar e transcrever sem bloquear o ditado | Download e transcrição têm etapas distintas no mesmo trabalho, com limite de bytes e de duração. Os testes cobriram limite real, tempo, cancelamento, prioridade de ditados e reuniões e o envio ao motor pela fila de arquivos. |
| Nota editável e descarte da mídia | O teste com áudio sintético salvou título e trecho com horário numa base em memória. O endereço de teste ficou fora da nota. O arquivo já estava removido ao entregar o texto para salvar. O cancelamento antes de iniciar não chamou o download nem gerou nota. |
| Execução local com YouTube | O teste usou a cópia pública de [Big Buck Bunny](https://www.youtube.com/watch?v=YE7VzlLtp-4), da Blender Foundation, sob licença [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). O auxiliar baixou a faixa disponível e o decodificador Rust leu o áudio localmente. A transcrição que vira nota foi testada com voz sintética. |
| Privacidade | Links diretos são verificados na resolução e em cada redirecionamento. A ferramenta [yt-dlp 2026.12.12](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12) foi instalada com verificação de integridade e opera sem login, cookies ou componentes remotos. Vídeos que exigem verificações adicionais podem ficar indisponíveis. |

A revisão independente identificou a possibilidade de o app sair antes de apagar uma mídia parcial. O fechamento normal aguarda a tarefa do link processar o cancelamento e remover o arquivo. Um encerramento forçado do sistema ainda pode deixar a mídia na pasta temporária do Windows.

## Entrega e testes

- Windows. `cargo fmt --check`, `cargo clippy --release --locked --all-targets -- -D warnings` e `cargo build --release --locked` passaram. A suíte Rust completa com `--include-ignored --test-threads=1 --skip models::tests::tiny_download --skip downloads_a_public_` passou com 397 testes. Os dois testes HTTPS reais foram executados à parte e passaram, somando 399 testes distintos. O download do modelo Tiny ficou fora da repetição.
- Instalação Windows. A versão 0.15.0 foi colocada no caminho habitual com confirmação do SHA-256 `15CBB407B262C287E5E5932786EBE2B114E9E6E1FAE928A22F306CD6E2A06FB0`. A versão 0.14.0 ficou preservada e a sessão que já estava aberta continuou em execução. A troca em uso acontece ao encerrar pela bandeja e reabrir.
- Mac. Clippy cruzado para Apple Silicon passou para o código Rust. O ZIP extraído tinha 209 arquivos, versão 0.15.0 e SHA-256 `00DC4872B63FF97D015C213E04411789170DBED1E67D4AF466A8E121FDB7CB9B`. Os cinco testes de instalação passaram. A compilação e a execução num Mac físico ficam pendentes.

O ponto de teste manual das fases 17 e 18 inclui ditar no Bloco de Notas com o microfone, alternar o motor, abrir a nota criada por um link e testar o cancelamento no aplicativo. Nenhum microfone, histórico real ou conta externa foi usado na verificação automatizada.
