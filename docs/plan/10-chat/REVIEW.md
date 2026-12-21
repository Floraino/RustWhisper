# 10 — Chat com fontes no Windows 11

## Critérios de aceite

| Critério | Resultado | Evidência |
|---|---|---|
| 1. Local por padrão e confirmação individual | Verificado localmente | Consulta real ao Qwen3 4B com uma nota fictícia. A mesma pergunta com OpenRouter e Enter parou na prévia com destinos, modelo, aviso de custo, pergunta e trecho. Nuvem conferida com servidor de teste e credenciais artificiais. Disponibilidade, saldo e resposta dos provedores reais não foram validados. |
| 2. Seleção de fontes | Atendido nos testes | Notas, ditados e importados. Acentos, tarefas pendentes, título sem corpo, escopos vazios ou excluídos, períodos e pastas com subpastas. As continuações reconhecidas no filtro geral reusam apenas fontes ainda válidas. |
| 3. Resposta verificável | Atendido na amostra | A pergunta sobre a apresentação do projeto fictício Aurora retornou “Às 14 horas.” e um cartão com título, data e o trecho da nota. Reabertura confirmou a persistência. Exercitados falta de evidência, referência inválida, fonte apagada, trecho desatualizado e edição seguida de nova consulta. A validação dos vínculos não garante que a IA interpretou corretamente as fontes. |
| 4. Histórico | Atendido nos testes | Busca, continuação, arquivamento, restauração, exclusão por confirmação e opção de apagar os chats ligados à nota. Exclusões preservam os totais. A base de teste após a consulta continha uma nota, um ditado, uma conversa, uma resposta e uma citação. `PRAGMA integrity_check` retornou `ok` e `PRAGMA foreign_key_check` retornou zero linhas. |
| 5. Pergunta por voz | Parcialmente verificado | Testes do destino da fala, cancelamento e rascunho. A gravação da pergunta não vai à nuvem nem é salva como ditado. Regressão da transcrição local com voz artificial. Resta conferir o atalho físico, a bolinha e a voz de Pedro com o microfone. |

A interface foi conferida em 1192 × 800 e 490 × 615 px nos dois temas. Telas de conversa vazia e salva, pergunta longa com rolagem, prévia externa e confirmação de exclusão. A compilação auxiliar tinha perfil isolado, sinal de janela separado, atalho e microfone desativados. O ensaio de interação impedia a chamada de chat externo. Não foram lidos dados pessoais. As imagens não medem a equivalência quadro a quadro das animações.

## Revisões e correções

- A revisão de dados encontrou o risco de usar trechos antigos ainda contidos na nota alterada. A versão da fonte é conferida antes do envio e ao salvar. O aviso junto à citação diferencia as revisões da mesma nota. Corrigimos cortes no meio de números, busca só pelo título, prioridade de tarefas em aberto e resposta contendo a chave em JSON com escapes.
- A revisão da interface encontrou sobreposição entre leitura de ditado e prévia, destino incorreto ao perder foco, perda de rascunho ao trocar de conversa, estado de arquivo após nova pergunta e aviso tardio de fonte alterada. Corrigimos esses casos e o posicionamento do campo em janelas estreitas. A lista compacta dá lugar ao rascunho ao receber a pergunta falada.
- A busca usa palavras e seleciona até cinco trechos de até 1.000 bytes. Sinônimos e detalhes de textos longos podem ficar de fora. Ao cancelar, o resultado é descartado. O processamento local já iniciado pode durar até o fim da consulta e serviços externos podem cobrar uma transmissão já iniciada.

## Verificação final

Amostra isolada iniciada na bandeja antes de carregar modelos. A bolinha ficou acessível com o painel oculto e permitiu reabri-lo. A memória depende do Windows e dos modelos em uso.

```text
Win32 Layered NoActivate ToolWindow Topmost = True
Cantos DWM = 2
Dimensões janela 1192×800, cliente 1192×800, altura da moldura 0 px
Conjunto de trabalho privado (MiB) = 41.03
Filhos de reconhecimento = 0
CPU oculto 3,5 s (ms) = 0
Painel reaberto = True
Ocultou novamente = True
```

Em 20/12/2026, `cargo fmt --check` e `cargo clippy --release --all-targets --locked -- -D warnings` passaram. A suíte completa passou nos 219 testes, incluindo o download do modelo público Tiny. Seguem trechos da saída.

```text
cargo test --release --locked -- --include-ignored --nocapture --test-threads=1
test chat::tests::cloud_requires_frozen_preview_and_current_sources ... ok
test cloud::chat::tests::cancellation_prevents_sending_and_discards_late_replies ... ok
test correction::chat::tests::installed_model_abstains_when_evidence_is_missing ... ok
test correction::chat::tests::installed_model_cites_only_the_relevant_source ... ok
test history::chats::tests::deleting_note_can_preserve_or_remove_related_chats_even_archived ... ok
test history::sources::tests::keeps_whole_numbers_and_prioritizes_open_tasks ... ok
test result: ok. 156 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.60s
test controller::note::speaking_a_question_never_uses_cloud_retention_or_external_delivery ... ok
test ui::chat::work::a_spoken_draft_returns_to_the_composer_from_the_compact_list ... ok
test ui::chat::work::cloud_cannot_skip_review_or_use_an_edited_preview ... ok
test ui::chat::work::edited_badge_belongs_only_to_the_older_citation ... ok
test ui::chat::work::protect_draft_before_switch_and_activate_new_question ... ok
test ui::tests::a_late_spoken_question_cannot_land_in_the_next_chat ... ok
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
Prévia de 9000 ms em 133 ms
Final em 131 ms
Aquecimento em 4680 ms
Correção em 164 ms
test portuguese_dictation_to_local_history ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.33s
cargo build --release --locked
Finished `release` profile [optimized] target(s) in 0.27s
python -X utf8 native/test_engine.py
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
```

Os tempos medem um ensaio de reconhecimento e correção de voz artificial. A duração do chat não foi medida.

## Instalação e teste manual

Versão 0.7.0 com 14.853.120 bytes em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. SHA-256 do executável compilado e instalado `C480A34EFCBE9EB7CFA5288C964FA3BF4D6CB7A1F7F73830028032292790B2DF`. Conferidos o sinal de instância de produção, a ausência dos identificadores do ensaio e a cópia de segurança da versão 0.6.0. A sessão em uso foi preservada.

1. Escolha **Sair** pelo ícone da bandeja e abra o RustWhisper novamente.
2. Em **Notas**, crie uma nota de teste com horário e tarefa. Clique em **Perguntar** e confira a resposta e o link para a nota.
3. Use o microfone do chat. Confira se pode cancelar e se a pergunta aceita volta como rascunho sem alterar o total de ditados. Revise e envie com **Neste PC**.
4. Reabra a conversa e confira a fonte. Encerrar este ponto de teste com Pedro antes de iniciar a fase 11.
