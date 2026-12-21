# Verificação da fase 07

Prévia 0.4.0 para Windows 11, 20/12/2026. Instalada em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. O arquivo anterior foi preservado em `RustWhisper-0.3.0.exe`. O processo já aberto continuou executando a versão anterior. Para trocar, escolha **Sair** na bandeja e abra o executável novamente.

| Critério do SPEC | Resultado | Evidência |
|---|---|---|
| 1. Dicionário | Atendido nos testes | Lotes, erro sem gravação parcial, duplicatas, edição, exclusão, pesquisa, acentos, compostos, frases longas e limite das dicas. O motor tenta novamente sem dicas ao detectar recitação. É uma heurística, que também pode atingir uma lista ditada na mesma ordem. |
| 2. Snippets | Atendido com limite por editor | Expansão única, data, hora, palavras preservadas e frases no meio do texto. Um controle Edit de teste recebeu três linhas com tabulação. Campos sem suporte exigem revisão e cópia, conforme [ADR 0006](../../decisions/0006-insercao-multilinha.md). |
| 3. Correção local | Atendido nos cenários executados | Ollama portátil 0.40.25 e Qwen3 4B instalados e testados. Opção desligada por padrão. Verificações de modelo, porta e resposta. O teste sintético corrigiu uma repetição e pontuação. Cobertos atraso, falha, cancelamento e frases protegidas. A validação não garante o sentido de toda pontuação. |
| 4. Histórico | Atendido nos testes | Base antiga sintética, duas versões, busca, cópia, exclusão conjunta, estatísticas do original e recuperação de ambas em falha. O teste integrado foi da voz artificial à gravação com snippet e à consulta com o termo original. |
| 5. Painel e prévia | Atendido nos testes locais | Comparação visual com a referência 1.12.7, temas claro e escuro, larguras 490 e 1192. Testes de teclado simulado, prévia, foco, bandeja, movimento e movimento reduzido. A janela de teste usou perfil e sinal de instância isolados e atalho global inativo. Essas alterações temporárias saíram antes da compilação final. |

## Revisões

A revisão independente identificou a recusa de quebras de linha, o descarte da versão original em falha de gravação, a conferência do modelo na hora do uso e os casos de compostos e listas recitadas. Foram corrigidos e testados. A revisão visual apontou a dica truncada, a posição dos textos da lista e o contraste de campos ativos. Ajustei os campos e conferi as capturas novas. A ilustração é vetorial, desenhada pelo aplicativo.

O primeiro carregamento do Qwen excedeu 30 s. Em outro teste o modelo gerou explicações até o limite da resposta. O aplicativo prepara o modelo em segundo plano com uma frase fixa, interrompe a geração ao fim da primeira linha e valida as palavras. O ditado aguarda até 3 s pela correção. A primeira frase pode sair sem revisão enquanto o modelo carrega. Os tempos abaixo são amostras distintas, não uma previsão de latência ponta a ponta.

## Validação final

Passaram `cargo fmt --check`, `cargo clippy --release --all-targets --locked -- -D warnings`, `cargo build --release --locked` e `cargo test --release --locked -- --include-ignored --nocapture --test-threads=1`. A suíte Rust somou 110 testes.

```text
test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.38s
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.69s
Carga e cancelamento em 609 ms
Prévia de 750 ms em 289 ms
Prévia de 3000 ms em 100 ms
Prévia de 7000 ms em 132 ms
Prévia de 9000 ms em 140 ms
Final em 142 ms
Aquecimento em 4833 ms
Correção em 149 ms
```

O preparo do motor com `scripts/setup.ps1 -BridgeOnly`, a conferência de arquivos instalados por `scripts/setup-correction.ps1`, `python -X utf8 native/test_engine.py` e o teste de janela no Windows produziram estes resultados.

```text
Ollama e qwen3:4b verificados. A correção continua opcional.
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
Win32 Layered NoActivate ToolWindow Topmost = True
Cantos DWM = 2
Dimensões janela 1192×800, cliente 1192×800, altura da moldura 0 px
Dimensões janela 64×64, cliente 64×64, altura da moldura 0 px
Conjunto de trabalho privado (MiB) = 40.79
Filhos de reconhecimento = 0
Privada MiB = 78.93
CPU 5 s (ms) = 0
Painel oculto = True
Controle ativo = True
Painel reaberto = True
Ocultou novamente = True
```

O SHA-256 do executável instalado corresponde ao da compilação final, `DF076CB0F7FEF21B2DF8A5B7127484A54C87EADB73C51257E3895D92B727BB78`. Não houve uso de microfone, base pessoal, editor de trabalho ou alteração de inicialização. Falta conferir voz natural, atalho físico e inserção nos aplicativos de uso diário. [Roteiro para testar](../../../README.md#dicionário-e-atalhos-de-voz).
