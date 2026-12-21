# Verificação da fase 05

Prévia 0.3.0 em Windows 11, 20/12/2026. As capturas usam um perfil de teste separado, com dados fictícios. As sequências da bolinha foram renderizadas em Rust a partir de eventos sintéticos. Os comandos temporários de captura foram retirados antes de compilar a prévia.

| Critério | Resultado | Evidência |
|---|---|---|
| Janela integrada | Atendido no Windows testado | Janela e cliente com 1192 × 800. O Windows devolveu 2 para a preferência de cantos arredondados. Lateral de 192, barra de 48 e painel interno de raio 12. Conferência visual em 1192 × 800 e 490 × 615. |
| Histórico e busca | Atendido com dados de teste | Na interface, o evento de Ctrl+K e a consulta sem acento mostraram dois resultados de dias diferentes. Testes de paginação além de 50, consulta vazia, acentos, caracteres especiais e entrada inválida. Confirmação de exclusão na linha. |
| Bolinha, painel e avisos | Atendido em testes sintéticos e de janela | 33 quadros por modo com posição ancorada. Testes de arraste, recolhimento, fluxo real de confirmação após fechar, rolagem, áreas de clique e avisos de 3 a 5 s. Os estilos de janela impedem que ela tome o foco. |
| Configurações e animações | Atendido em capturas e testes de lógica | Preferências, Atalhos e Sistema com menu lateral ou abas na largura menor. Dois temas. O teste de busca cobre o caso em que Ctrl+K inicia o ditado. Falta confirmar voz, atalhos físicos e inserção no editor. |

## Correspondência com a referência

Código da [versão 1.12.7](https://github.com/OpenWhispr/openwhispr/tree/34ff0ff1f924b51e448237483fc3c46e6e3b1b23). A paleta vem dos estilos de tema, a estrutura de ControlPanelSidebar e ControlPanelTopBar. A bolinha segue VoicePill, a sequência de voicePillPresentation e os estilos de dictation-panel. Os avisos seguem ToastCard e toastPresentation.

O desenho e os eventos são nativos. A fonte pública alternativa é Noto Sans. O fundo dos botões com texto branco foi escurecido após a revisão de contraste. O medidor usa picos de áudio do gravador existente. A área flutuante mostra até quatro linhas de transcrição com rolagem na revisão. Os avisos exibem até seis linhas. Ações de recursos de fases futuras permanecem fora da navegação.

## Revisão e correções

A revisão independente encontrou conflito de tecla, consulta durante gravação, resultados antigos após exclusão, data antiga após recuperar foco e corte no fechamento com aviso. A revisão de movimento também identificou a sobreposição de uma mensagem na onda ao recolher. O teste reproduziu a falha antes da correção. Novos quadros dos dois modos e os avisos foram conferidos. A revisão de acabamento aprovou o contraste do botão Começar em 4,62 para 1. Ver [decisões](../../decisions/0004-atalhos-e-inicializacao.md).

## Saída da verificação

```text
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
Win32 Layered NoActivate ToolWindow Topmost = True
Cantos DWM = 2
Dimensões janela 1192×800, cliente 1192×800, altura da moldura 0 px
Dimensões janela 64×64, cliente 64×64, altura da moldura 0 px
Painel oculto = True
Controle ativo = True
Painel reaberto = True
Ocultou novamente = True
```

A [verificação da fase 06](../06-estatisticas/REVIEW.md) traz a suíte completa. A revisão das imagens não mede a fluidez em tempo real.
