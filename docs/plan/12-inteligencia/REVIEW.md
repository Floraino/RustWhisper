# Revisão da fase 12 — Inteligência de reuniões

A [referência do OpenWhispr](https://github.com/OpenWhispr/openwhispr/tree/34ff0ff1f924b51e448237483fc3c46e6e3b1b23) e o comportamento observado estão registrados no [STATUS](../STATUS.md) e no [ADR 0012](../../decisions/0012-inteligencia-local.md).

## Critérios de aceite

| Item | Evidências |
|---|---|
| 1. Vozes | Sherpa ONNX 1.13.8, Pyannote Segmentation 3.0 e CAM++ Advanced instalados e verificados. O teste local distinguiu a alternância A, B, A, B de Maria e Zira do Windows. Também exercitou silêncio, voz única e limite de duração. A seleção das oito vozes com maior duração foi validada com resultados sintéticos. Uma voz que soma menos de um segundo pode ser descartada. |
| 2. Áudio temporário | Os testes cobriram remoção em sucesso, falha e abandono, limpeza de sobra simulada, preservação de arquivo alheio e retenção desligada. A análise usa somente os trechos com texto, na ordem gravada no banco. O relógio original continua intacto. A retenção voluntária continua independente. |
| 3. Pessoas | Alterar um nome, corrigir uma fala e juntar rótulos preservaram a outra reunião e a transcrição original. Atribuição pela duração predominante por linha. Pessoas sobrepostas, cortes curtos e eco ainda podem exigir correção. Nenhum perfil de voz é salvo. |
| 4. Resumo | Testes locais de decisões, tarefas, responsável, prazo e questões em aberto, marcação reversível, horários de gravação excluídos da validação de prazo, resposta inválida e resultado que chega depois da edição de nomes. A nota manual e a versão anterior sobrevivem a falhas. |
| 5. Modelos | Cinco formatos padrão e um personalizado exercitados com Qwen3 4B local. O banco em memória validou criação, edição, exclusão e rejeição de nomes reservados e instruções inválidas. |
| 6. Perguntas | Pergunta sobre duas falas distantes, pessoa e prazo, ausência de informação, fonte inválida e salto para a página correta da fala original. Referências limitadas às próprias falas. A nota e o resumo ajudam na seleção local. O chat da reunião ignora credenciais da nuvem. |

## Revisão e limites

- Três revisores independentes conferiram voz, histórico e interface. Ajustes na recuperação antes de abrir o banco, na saída durante a análise, no isolamento de edição, na remoção de modelos e nas respostas atrasadas. A edição de nomes, o resumo e as perguntas usam a mesma nota sem atualizar o texto transcrito.
- O resumo aceita até 256 KiB de entrada, lê partes de até 10 KiB e reúne os itens em ordem. O limite é 120 s por parte e cinco minutos no total. Pode haver repetição ou interpretações incorretas, especialmente em decisões que mudam ao longo da conversa. A consulta seleciona até 20 trechos, com até oito fontes por resposta. Não há garantia de que a busca encontre todas as falas relevantes.
- O uso de áudio temporário pede autorização dos participantes. Há limpeza ao acabar e na próxima abertura após queda. A remoção normal de arquivo não é apagamento físico garantido. O banco local não possui senha própria.
- A verificação visual usou uma cópia de teste com dados inventados, sem captura de dispositivos, atalhos de sistema ou conexão com agendas. Conferidos temas claro e escuro, janela estreita e normal, edição de pessoa, modelo, perguntas e salto ao trecho com destaque. Nenhum dado ou áudio pessoal entrou nos testes.

## Ajustes verificados

- O Sherpa marcou 4,064 s para um corte de 4 s. Permitir até 0,2 s no último quadro e limitar a referência ao fim real corrigiu o teste de áudio cortado.
- A revisão identificou que o relógio da gravação podia virar prazo. O resumo recebe apenas o nome e o texto da fala. O horário continua visível no original. Um teste rejeita o prazo que só aparece no relógio e o aceita quando também é citado.
- No primeiro ensaio de tela com o Qwen, uma promessa em primeira pessoa ficou sem resposta e o resumo anterior foi preservado. A consulta agora separa a pessoa do texto. O resumo diferencia material com anotações de uma transcrição sem anotações. Repetido o ensaio, o modelo devolveu o responsável e o prazo. A fonte abriu o trecho de 31 segundos.
- Fora da suíte, uma cópia isolada exercitou o caminho da fila de quatro trechos até o banco em memória com o Sherpa instalado. As amostras usaram duas vozes sintéticas, o texto foi simulado. Resultado de `four_turns_in_one_meeting` igual a `1 passed; 0 failed`. As atribuições alternaram entre as duas pessoas. Nenhum trecho foi retido e a pasta temporária ficou vazia.
- Na cópia de teste com a captura, a agenda e o atalho global desativados, a bandeja abriu com o painel oculto e a bolinha visível. O botão direito reabriu o painel e o fechamento o ocultou de novo. A moldura ocupou 0 px, a preferência de cantos do Windows retornou 2 e o processo usou 40,98 MiB de memória física privada em uma amostra, sem motores filhos. Esse valor não representa o consumo com modelos ativos.

## Verificação final


No Windows, o código de distribuição de `297fff0` passou em `cargo fmt --check`, `cargo clippy --release --all-targets --locked -- -D warnings` e `cargo build --release --locked`. Saída resumida de `cargo test --release --locked -- --include-ignored --nocapture --test-threads=1` e `python -X utf8 native/test_engine.py` em 21/12/2026.

```text
test result: ok. 207 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 64.90s
test result: ok. 79 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.99s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.67s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
```

Total de 289 testes Rust aprovados e duas verificações da ponte nativa. A rotina de integração executou a suíte sem ignorados explícitos após cada módulo, corrigiu as falhas encontradas e incluiu os testes de modelos reais na rodada final. As cópias de trabalho foram conferidas contra as versões integradas e liberadas.

O arquivo instalado em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe` tem 16.172.032 bytes. Conferência SHA-256 após a troca.

| Arquivo | SHA-256 |
|---|---|
| RustWhisper.exe (0.9.0) | `E585896E2F6D0C88B3C715CDA2C69D61EE7CAAF7CFCC6B680D276E21524D1F58` |
| RustWhisper-0.8.0.exe | `968948C6516DF6B6AF39D4F6470333EFCFA44B6B8B2D30A38F70E2495EC2A1B6` |

## Ponto de verificação de Pedro

A versão aberta ficou em execução. Usar **Sair** na bandeja e reabrir o executável. Seguir o [teste de reuniões](../../../README.md#reuniões) e o [roteiro após a chamada](../../../README.md#depois-da-reunião). Conferir a sugestão de reunião, autorização, entrada e saída físicas, nomes, tarefas e fontes com uma chamada autorizada. A captura física, eco, sobreposição, teclado físico e leitor de tela aguardam uso manual. Fase 13 não iniciada.
