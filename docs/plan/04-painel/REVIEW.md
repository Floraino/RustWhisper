# Verificação da fase 04

Prévia 0.2.0, Windows 11, 20/12/2026. Execução em perfil isolado com texto e níveis de áudio sintéticos. O histórico de uso ficou fora dos testes.

| Critério | Resultado | Como foi conferido |
|---|---|---|
| Cabeçalho e bandeja | Atendido no ensaio nativo | Janela e área interna com a mesma altura. O painel sumiu com WM_CLOSE, a bolinha permaneceu e o comando de reabrir trouxe a janela de volta. O teste de Sair com painel oculto falhou antes da correção e passou depois. Falta experimentar o menu com o mouse. |
| Posição e foco | Atendido nos testes | Área útil com barra de tarefas, escala de 125%, quatro cantos, arrasto limitado, gravação de posição e estilo Win32 sem ativação. Área útil do monitor principal. Falta testar em monitores físicos de escalas diferentes. |
| Animação e contraste | Atendido nas capturas | Quadros a cada 40 ms nos dois modos. Disco, brilho, abertura, texto, nível e fechamento. Segunda revisão aprovou a remoção do logotipo duplicado e a igualdade do estado final nos dois modos. Não foi medido o ritmo dos quadros no monitor. |
| Ações e revisão | Atendido nos testes | O alvo de Enviar segue os limites arredondados. Pressionar e soltar têm de coincidir. Revisão longa rola sem mudar de aplicativo. Cancelar descarta respostas atrasadas. O teste local confirmou um registro do resultado completo. |
| Painel | Atendido nas capturas e testes de lógica | Ditado, gravação simulada, preferências, histórico, temas claro e escuro, 840 × 660 e 470 × 570. Controles do painel identificados por nome. A bolinha não recebe foco de teclado. O painel e o atalho oferecem controle de gravação pelo teclado. Falta testar com leitor de tela. |
| Versão otimizada | Atendido | Compilação final e soma SHA-256 verificadas. Cópia da 0.1.0 antes da troca. Aguardando o [teste manual](../../../README.md#primeiro-teste). |

## Revisão e limites

A revisão independente identificou uma área vazia que aceitava Enviar, perda da bandeja ao reiniciar o Explorer, Ctrl direito capturado antes da combinação e início invisível dos ditados longos. Os alvos agora seguem as formas desenhadas, a perda de registro muda o X para encerrar, o seletor aguarda soltar Ctrl direito e a revisão tem rolagem. Não foi reiniciado o Explorer durante o teste.

A revisão visual pediu clareza na diferença entre Colar e Enviar. A captura do botão com nome e símbolo de Enter recebeu **ship** nesse ponto. A revisão das sequências de movimento recebeu **ship** para a bolinha. As duas avaliações se limitam aos quadros inspecionados.

As capturas usaram o renderizador real, com seleção temporária de tela e estado artificial de gravação. O teste de ciclo da janela enviou mensagens somente às janelas do processo de teste. Um gancho temporário encaminhou o evento Sair, sem clicar no menu. O eframe precisava de um quadro para concluir a saída em segundo plano. O gancho e as opções de captura foram retirados antes da compilação final.

## Medições

```text
Win32 Layered NoActivate ToolWindow Topmost = True
Dimensões janela 840×660, cliente 840×660, altura da moldura 0 px
Dimensões janela 68×68, cliente 68×68, altura da moldura 0 px
Conjunto de trabalho privado (MiB) = 53.1
Filhos de reconhecimento = 0
Privada MiB = 90.43
CPU 5 s (ms) = 0
Painel oculto = True
Controle ativo = True
Painel reaberto = True
Ocultou novamente = True
Evento Sair encerrou mesmo oculto = True
```

A memória física privada em repouso subiu de 39,94 para 53,1 MiB na amostra. O valor de 90,43 MiB é memória privada comprometida, uma métrica diferente. Não houve tempo de CPU mensurável na janela de cinco segundos. Nenhuma dessas medidas inclui o modelo carregado.

`cargo fmt --check`, `cargo clippy --release --all-targets --locked -- -D warnings` e `cargo build --release --locked` concluíram com código 0. Os [55 testes](../03-ao-vivo/REVIEW.md) passaram. O executável instalado tem 7.763.968 bytes e SHA-256 `B40B1481F5B10DEB344A5FDACE070B5BEC7157F76597840B9E5913EAFED71A90`.
