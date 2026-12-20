# Verificação da fase 03

Windows 11, 20/12/2026. Modelo local Large V3 Turbo Q5. A validação usou voz artificial em português, sem microfone. O [teste de Pedro](../../../README.md#primeiro-teste) ainda é necessário.

| Critério | Resultado | Evidência |
|---|---|---|
| Prévia e transcrição final | Atendido no motor | Uma prévia pendente por vez, com até 9 segundos recentes. O controlador pede uma a cada 750 ms quando há áudio suficiente. O teste local verificou palavras nas quatro prévias e na frase final de 9,70 s. |
| Atalho e modos | Atendido em testes de eventos | Combinações, F1 a F24 e Ctrl direito, alternar, segurar, troca com conflito, repetição e liberação. A captura no painel reconheceu teclas de função e números em testes. Falta validar no teclado físico. |
| Foco e Enter | Atendido em testes de lógica | Trocar de janela e voltar invalida a autorização. Modificadores bloqueiam a entrega. Apenas Enviar acrescentou um par de pressionar e soltar Enter. Nenhuma entrada foi injetada em editor real. |
| Falhas e cancelamento | Atendido em testes | Geração antiga, cancelamento na fila, silêncio, áudio inválido, motor encerrado na prévia ou antes de finalizar. Uma falha de comunicação no final admite uma única nova tentativa. |

A revisão independente encontrou duas falhas reproduzidas antes das correções. Shift com letra permitia disparar o ditado ao escrever uma maiúscula. A queda do motor antes do final devolvia o erro 232 do Windows. Ambos os testes passaram depois das correções. A seleção de Ctrl direito ganhou um aviso porque a tecla participa de combinações comuns. A consulta a cada 10 ms pode perder toques muito curtos. Controles de navegador com o mesmo identificador nativo podem parecer o mesmo destino.

## Saída da execução final

`cargo test --release --locked -- --include-ignored --nocapture` no projeto integrado, incluindo os testes de 04.

```text
test result: ok. 40 passed; 0 failed; 0 ignored
test result: ok. 13 passed; 0 failed; 0 ignored
Carga e cancelamento em 759 ms
Prévia de 750 ms em 321 ms
Prévia de 3000 ms em 118 ms
Prévia de 7000 ms em 223 ms
Prévia de 9000 ms em 149 ms
Final em 126 ms
test result: ok. 2 passed; 0 failed; 0 ignored
```

O tempo da prévia é o processamento do trecho sintético fornecido. A coleta do trecho acontece à parte. Os tempos variam com a carga da máquina e com o modelo já carregado ou frio. Não houve medição de fala até a inserção em um campo real.

`python -X utf8 native/test_engine.py`

```text
OK: sinal de prontidão e fim normal
OK: entrada vazia, truncada, excessiva ou inválida
```
