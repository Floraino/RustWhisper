# Verificação da fase 06

Windows 11, 20/12/2026. Prévia instalada em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. A versão anterior foi preservada em `RustWhisper-0.2.0.exe`. A instalação e a cópia foram verificadas pelo conteúdo dos arquivos.

| Critério | Resultado | Evidência |
|---|---|---|
| Totais locais | Atendido em testes | Palavras, ditados, tempo de fala, palavras por minuto, minutos poupados em relação a 40 PPM, sequência e recorde. Os quatro filtros usam dias locais. Excluir texto mantém totais. Zerar totais não apaga textos. |
| Calendário | Atendido em testes e capturas | Seis meses, histórico vazio, 29 de fevereiro, virada de ano, começo de semana na segunda-feira, alinhamento de domingos e quintas, dias faltantes. A data recupera a prioridade do teclado após focar a grade. |
| Iniciar com o Windows | Atendido no modo de abertura e nos testes de lógica | Comando entre aspas, limite de tamanho, perfil ausente, erro de acesso e conflito de outra instalação. Teste real com --tray, relançamento manual, segunda abertura oculta e sinal antecipado. Não alteramos a opção no registro nem reiniciamos o Windows. |
| Distribuição e consumo | Atendido | O executável instalado abriu, ocultou e reabriu com perfil sintético. Uma amostra em repouso mediu 50,47 MiB de memória física privada. O motor estava descarregado. |

A revisão apontou que duas instâncias poderiam gravar o mesmo atalho. Agora, na mesma sessão, a segunda abertura manual exibe o painel existente. A solicitação de ocultar no início antecede a criação da bolinha para a abertura manual ter prioridade. Ver [ADR 0004](../../decisions/0004-atalhos-e-inicializacao.md).

## Saída real

`cargo fmt --check`, `cargo clippy --release --all-targets --locked -- -D warnings` e `cargo build --release --locked` terminaram com código 0. Em `cargo test --release --locked -- --include-ignored --nocapture`, 75 testes passaram, incluindo dois com o motor local. Os números abaixo são da voz artificial e medem o processamento dos trechos. Não incluem o tempo até juntar áudio suficiente para cada prévia.

```text
test result: ok. 50 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
Carga e cancelamento em 724 ms
Prévia de 750 ms em 337 ms
Prévia de 3000 ms em 118 ms
Prévia de 7000 ms em 216 ms
Prévia de 9000 ms em 146 ms
Final em 125 ms
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

`python -X utf8 native/test_engine.py` e a verificação das janelas do processo de teste no Windows produziram os seguintes resultados.

```text
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
Iniciou oculto = True
--tray encerrou com sucesso, painel visível = False
--manual encerrou com sucesso, painel visível = True
Abertura manual antecipada exibiu o painel = True
Conjunto de trabalho privado (MiB) = 50.47
Filhos de reconhecimento = 0
Privada MiB = 90.92
CPU 5 s (ms) = 0
```

A medição de CPU é uma amostra de cinco segundos. Falta o [teste manual](../../../README.md#primeiro-teste) de fala real, atalhos físicos e colagem no editor. Ponto de parada antes da fase 07.
