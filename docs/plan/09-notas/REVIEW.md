# 09 — Verificação no Windows 11

## Aceite

| Critério | Resultado | Verificação |
|---|---|---|
| 1. Editor e pastas | Atendido nos testes | Autossalvamento após 800 ms, falha de escrita, reabertura, acentos, título e corpo, pastas com um nível de subpastas, realocação e recusa de exclusão de pasta ocupada. Barra de Markdown básico, edição e prévia, Ctrl+B, desfazer, tarefas e busca com Ctrl+K. Conferência visual em 1192 e 490 px com os dois temas. |
| 2. Ditado e histórico | Parcialmente verificado | Voz sintética reconhecida no PC, criação de nota a partir do histórico e conferência dos totais. Testes de destino capturado na origem, cursor Unicode, entrega tardia e botão da bolinha sem Enter. Não usei o microfone pessoal nem validei as teclas físicas. |
| 3. IA local | Atendido na amostra | Qwen3 4B instalado, três ações com texto artificial. Falha da IA não bloqueia o salvamento. A resposta fica separada e a edição posterior não é sobrescrita. Limite por pedido de 8 KiB e 120 s. Conferir sempre o sentido da sugestão. |
| 4. Importação | Atendido com dados sintéticos | Cópia temporária SQLite na memória, arquivo original imutável. Rejeição de arquivos auxiliares pendentes, estruturas desconhecidas e contas ou espaços ambíguos. Importação confirmada por clique gerado no painel de teste. A cópia artificial tinha duas pastas, uma nota com resumo e transcrição, e um ditado com original. Ao repetir, a prévia indicou zero itens novos. Teste de falha no último item do lote seguido de nova tentativa bem-sucedida. |
| 5. Estatísticas | Atendido | A verificação independente do banco de teste encontrou um ditado local e um importado, com apenas um contabilizado. `PRAGMA integrity_check` retornou `ok`. Edições, exclusão e repetição preservam os totais. |

## Revisão independente

A revisão da origem encontrou uma área pessoal vazia que bloqueava a leitura e o caso de uma transcrição antiga com aspas. Os dois foram reproduzidos em testes. Ajustamos o caminho sugerido para `%APPDATA%\open-whispr\transcriptions.db`. A cópia é feita somente ao clicar em conferir ou selecionar o arquivo.

A revisão da integração levou à captura do identificador da nota no evento do atalho e da bolinha, ao tratamento separado de erro da IA e falha ao salvar, à confirmação da pasta por nome, ao salvamento antes de excluí-la, ao limite de altura dos avisos e a ajustes de acessibilidade e de encerramento. Os testes também reproduziram e cobriram a área central do botão Inserir na nota.

As imagens e o clique de confirmação usaram uma compilação auxiliar com ambiente de dados isolado, sinal de instância próprio e atalho e microfone desativados. Não houve leitura de base pessoal nem uso de APIs pagas. Uma cópia manual criada com o OpenWhispr aberto pode omitir alterações recentes. O app precisa estar encerrado antes da cópia.

## Saída da verificação final

Em 20/12/2026, `cargo fmt --check` e `cargo clippy --release --all-targets --locked -- -D warnings` terminaram com código 0. A suíte de regressão inclui a verificação de download do modelo público Tiny. A importação, o teste de voz e as três ações de IA usaram somente recursos locais e dados fictícios.

```text
cargo test --release --locked -- --include-ignored --nocapture --test-threads=1
test correction::notes::tests::installed_model_responds_to_all_three_actions ... ok
test result: ok. 122 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.41s
test overlay::tests::note_action_clicks_always_save_without_sending_enter ... ok
test ui::notes::tests::failed_ai_does_not_disable_autosave ... ok
test result: ok. 51 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
test portuguese_dictation_to_local_history ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.22s
cargo build --release --locked
Finished `release` profile [optimized] target(s) in 0.52s
python -X utf8 native/test_engine.py
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
```

No ensaio de ditado sintético, a última prévia levou 188 ms e o reconhecimento final, 185 ms. O aquecimento para a correção local levou 7.326 ms e a correção, 204 ms. São medições pontuais.

## Instalação

Versão 0.6.0 de 14.579.200 bytes em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. SHA-256 do executável compilado e instalado `76DD578A725FB9923FACAB55A9D83CC12E70ADFDA64CFAA850E74256296914C2`. Conferidos o sinal de instância de produção e a ausência dos identificadores da compilação de teste. Cópia anterior verificada em `RustWhisper-0.5.0.exe`. O processo em uso foi mantido. É preciso sair pela bandeja e abrir o aplicativo de novo.
