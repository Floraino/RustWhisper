# Revisão da fase 11 — Reuniões

A [comparação das 14 fases](../../research/11-reunioes-e-paridade.md) foi conferida com a revisão pública `34ff0ff1f924b51e448237483fc3c46e6e3b1b23`. O GitHub e a cópia local apontavam para o mesmo código em 21/12/2026. A decisão de confirmar toda captura e usar agendas opcionais está no [ADR 0011](../../decisions/0011-reunioes-locais.md).

## Critérios do SPEC

| Critério | Resultado desta prévia |
|---|---|
| 1. Detecção e autorização | Atendido nos testes sintéticos. O Windows informa uso do microfone por outro processo. O aviso exige dois segundos, dura 30 segundos e **Agora não** adia por cinco minutos. Um minuto de inatividade permite nova sugestão. A bolinha abre o painel para confirmação. Dispensar ou expirar não cria nota. |
| 2. Fontes, indicador e fim | Atendido com simulações. Os controles separam microfone e uma saída do PC. Casos cobertos incluem pausa, retomada, silêncio, atraso, falha de captura, limite de fila, clique durante transição, pausa do relógio e bloqueio do ditado. A ligação física com os dispositivos aguarda uso manual. |
| 3. Texto e histórico | Atendido. Uma amostra de fala artificial percorreu o Whisper local até a nota. Sinal simulado de 611 segundos sem truncar. O texto disponível é salvo por trecho, com atualização da duração a cada 20 segundos durante silêncio. Conferidos interrupção, pesquisa, corpo da nota independente, contagem preservada, retenção opcional e exclusão. |
| 4. Calendários | Atendido para assinaturas iCalendar aceitas. Testes de validação de endereços, credenciais isoladas, eventos sobrepostos, horário de verão, títulos, exceções, recorrências e lembretes sem conta conectada. |
| 5. Interface | Conferidas capturas do painel em português, temas claro e escuro, janela normal e estreita, histórico e transcrição. A bolinha preserva a escolha do canto e a preferência de animação. Controles do painel usam os componentes de teclado do app. Pendente conferir com teclado físico e leitor de tela. |

## Diferenças e limites

- O sinal é de uso externo, sem ler abas do navegador ou reconhecer locutores. Um gravador pode disparar o mesmo aviso. Permissão negada, sessões ambíguas ou entrada inativa podem impedir detecção. O botão direito abre Reuniões mesmo assim.
- Com o áudio do PC ativo, a liberação do microfone externo após 30 segundos de uso e cinco segundos sem som remoto pode encerrar a sessão. Sem sinal confiável, vale um minuto de silêncio nos dois canais habilitados e sem mudo. Esta prévia não acompanha a identidade do programa para aplicar o caminho de dez segundos após a saída de um processo do OpenWhispr. Também não mistura várias saídas do Windows.
- O calendário é de leitura. A cada 15 minutos o app consulta o provedor diretamente. Lembrete até um minuto antes, com duração de dois minutos. O painel mostra o título próximo, o cartão flutuante o omite. A janela é de sete dias, com repetições simples diárias e semanais. Algumas agendas corporativas impedem a publicação. Regras avançadas podem aparecer apenas na data original. Eventos de dia inteiro ficam de fora.
- Silêncios longos são removidos. Guardar áudio conserva trechos por fonte. Uma interrupção brusca pode perder os últimos trechos em processamento. Se a fila de 16 trechos encher, o programa interrompe a captura e avisa. Identificação de pessoas, resumo e tarefas da reunião pertencem à fase 12.

## Revisão independente e evidências

O detector, a captura, a agenda e a sobreposição foram desenvolvidos em quatro cópias Git separadas. Conferi os arquivos e executei a suíte comum a cada integração. Passaram, respectivamente, 220, 226, 232 e 241 testes sem os opcionais. Recompilei a integração da agenda para evitar reutilizar o resultado anterior. Conferi os arquivos de cada cópia contra os commits antes de removê-las.

Três revisões independentes apontaram ajustes. Corrigidos o descarte do último pacote de áudio, o tratamento de trechos sem fala, a ordem das falas simultâneas e o cancelamento da fila quando a sessão termina. A agenda evita perder um lembrete durante ditado ou evento mais antigo. A tela limpa o link ao sair, para a reprodução sem controles visíveis, ignora pastas excluídas e separa o rótulo da transcrição local do conteúdo importado.

O ensaio de janela usou uma compilação isolada e dados artificiais, sem captura física, uso de conta, monitoramento do microfone ou atalho real. Em repouso na bandeja, uma amostra registrou 41,42 MiB de memória física privada antes de carregar modelos. Esse número não mede o consumo em uma reunião real. Simulei a saída durante a sessão, com o painel oculto, e li o resultado somente no banco de teste. A linha final significa reunião concluída, nove segundos de duração e retenção desativada.

```text
Win32 Layered NoActivate ToolWindow Topmost = True
Cantos DWM = 2
Dimensões janela 1192×800, cliente 1192×800, altura da moldura 0 px
Dimensões janela 372×120, cliente 372×120, altura da moldura 0 px
Painel oculto = True
Controle ativo = True
Painel reaberto = True
Ocultou novamente = True
Saída do processo = 0
Estado, segundos, retencao (1, 9, 0)
```

## Verificação final

A distribuição 0.8.0 passou na formatação, no Clippy sem avisos, nos 257 testes Rust com opcionais, na compilação e nas duas verificações da ponte nativa. Trechos da saída de 21/12/2026 em Windows.

```text
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
    Finished `release` profile [optimized] target(s) in 2.38s

cargo test --release --locked -- --include-ignored --nocapture --test-threads=1
test correction::notes::tests::installed_model_responds_to_all_three_actions ... ok
test models::tests::tiny_download ... ok
test result: ok. 180 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 35.06s
test controller::meeting::tests::synthetic_speech_reaches_meeting_note_through_local_engine ... ok
test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.21s
test portuguese_dictation_to_local_history ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.14s

cargo build --release --locked
    Finished `release` profile [optimized] target(s) in 0.26s
python -X utf8 native/test_engine.py
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
```

## Instalação e teste manual

Executável de 15.843.328 bytes em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. SHA-256 da compilação e do arquivo instalado `968948C6516DF6B6AF39D4F6470333EFCFA44B6B8B2D30A38F70E2495EC2A1B6`. Conferidos o sinal de produção, a ausência das marcas de teste e a cópia anterior `RustWhisper-0.7.0.exe` com o hash da [fase 10](../10-chat/REVIEW.md). O processo que já estava em uso foi mantido.

Para usar a nova versão, escolha **Sair** na bandeja e abra o RustWhisper novamente. Siga o [roteiro de reuniões](../../../README.md#reuniões) em uma chamada de teste autorizada. Confira se o aviso aparece no Meet, se os níveis reagem às fontes corretas, se a pausa e a retomada funcionam e se o texto aparece na nota. O teste com dispositivos, agenda real e participantes fica pendente.
