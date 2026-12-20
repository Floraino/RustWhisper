# Verificação da fase 01

20/12/2026, Windows 11, Ryzen 7 7700X, RTX 5060 Ti 8 GB. O teste usa fala artificial de 9,70 s gerada pela voz pt-BR do Windows. Nenhum acesso ao microfone ou ao histórico do OpenWhispr.

| Critério | Evidência |
|---|---|
| Preparação local | Atendido. Pacote b5907 e modelo Q5 verificados por SHA256. O teste isolado do setup compilou a ponte com MSVC. O log da execução direta indica `using CUDA0 backend`. |
| Porta privada de entrada e saída, falhas | Atendido. Pipes privados, sem servidor. `python -X utf8 native/test_engine.py` retornou `OK: sinal de prontidão e fim normal` e `OK: entrada vazia, truncada, excessiva ou inválida`. |
| Validação em Rust | Atendido. `cargo test` retornou `3 passed; 0 failed`. Rejeitou silêncio, dados inválidos, respostas incompletas e entrega após cancelar. `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` saíram com código 0. |
| Reutilização | Atendido para cinco execuções na mesma instância. Depois de dois ditados de teste na mesma sessão, o processo do motor terminou após 299,56 s observados a partir da detecção do segundo retorno, com o aplicativo de teste ainda vivo. O tempo configurado é 300 s. A medição precedeu a correção de aviso imediato de falha de carga da fase 02. A duração configurada segue a mesma. |
| Medição | Atendido. A latência é do envio ao retorno do texto, sem microfone, colagem ou revisão por IA. |

## Resultado de scripts/bench.ps1

```text
Duração do áudio 9.70 s
Carga 743 ms
Execução 1 em 341 ms
Execução 2 em 162 ms
Execução 3 em 157 ms
Execução 4 em 161 ms
Execução 5 em 189 ms
```

O teste confere três termos da frase sintética em cada retorno. A saída direta foi “A reunião começa amanhã às 9 horas. Preciso revisar o relatório e enviar uma mensagem para a equipe.” A voz disse “nove”.

## Processo isolado

Cronômetro de parede com `whisper-cli.exe -m <modelo> -l pt -f <pt.wav> -nt -bs 1 -bo 1 -nf -fa`. A primeira execução da frase levou 40.512 ms, incluindo 20.508 ms de codificação e 16.574 ms na etapa em lote. A causa dessa demora inicial não foi isolada. Em três novas partidas completas foram 1.182, 1.079 e 1.078 ms. Não houve comparação cronometrada com o OpenWhispr.

O revisor independente apontou a necessidade de fixar o destino de compilação, documentar a comparação e iniciar o ditado no teste de cancelamento. Os três pontos foram corrigidos.
