# Conferência do Modo Dev

Versão 0.18.1, só neste ramo. 2026-12-27.

## Verificações

- `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings`: sem avisos.
- `cargo test --release --offline`: 291 testes da biblioteca e 107 do aplicativo passaram.
- Checagem de tipos para Mac: passou. O Modo Dev não reconhece programas no Mac.
- Tela de conferência desenhada em imagem nos temas claro e escuro, antes das correções da revisão.

## Critérios

| # | Situação | Prova |
|---|---|---|
| 1 | Atendido, com teste parcial | leitura e recusa de arquivo inválido testadas; tela sem o arquivo não foi vista |
| 2 | Atendido | testes de programa, site, nota, pergunta e idioma |
| 3 | Atendido | testes da sessão e da bolinha |
| 4 | Atendido | teste do texto final e imagem da tela |
| 5 | Atendido | teste de uma linha |
| 6 | Atendido em simulação | falhas simuladas; rede real e 20 segundos não medidos |
| 7 | Atendido no pedido montado | nenhuma chamada real ao GPT |
| 8 | Parcial | só valores e ordem; mudança de sentido pode passar |
| 9 | Conferido por leitura | nenhum registro do texto |

## Revisão independente

Corrigidos: autorização própria para a IA, página de busca com "ChatGPT" no título, troca de janela e idioma automático que pulavam a conferência, envio pela bolinha, modo desligado durante a fala, espaços internos do texto, arquivo alterado por fora e reserva de custo quando o endereço não é encontrado. O aviso de mudança passou a considerar a ordem.

Aceitos: o título não prova o endereço do site; o aviso não entende o sentido; cancelar durante a espera da IA descarta a fala; a gravação do consumo pode passar um pouco dos 20 segundos; as palavras ficam fora do backup do aplicativo.

## Falta

Teste de Pedro com voz e com a chave do GPT: qualidade da resposta, custo, abertura do painel e colagem no Claude, ChatGPT e VS Code.

## Ampliação 0.18.2: mil palavras

- `cargo test --release --offline`, `clippy`, `fmt` e checagem de tipos para Mac: passaram.
- Teste automático: mil entradas únicas, dez categorias, cada exemplo usa a própria palavra, pesquisa e filtro.
- Tela desenhada em imagem nos dois temas. Corrigido o texto pouco legível da categoria escolhida no tema claro.
- Dezoito falas comuns passadas pela base local. Quatro davam sugestão sem sentido e viraram teste.
- Contagem corrigida em "dar", "nós" e "ter", que somavam "da", "nos" e "te".

**Sem revisão independente:** o Codex parou por falta de créditos e não produziu achados. A conferência foi do próprio autor. Falta também a resposta real do GPT com os exemplos de uso.

## Sobreposição 0.18.3

- Testes de Enter, Shift+Enter, tecla segurada, espera inicial, Esc, ordem do Tab, falta de destino, edição na caixa e contraste nos dois temas.
- Tamanho e centralização calculados em nove combinações de monitor e escala, de 1024×600 a 3840×2160, incluindo monitor em pé.
- Ensaio com a janela real (`covers_each_real_monitor`): cobriu o único monitor deste computador, 2560×1440, recebeu o foco, capturou o fundo e respondeu ao teclado com a janela principal oculta. O primeiro ensaio não cobria esse último ponto: sem avisos periódicos, a sobreposição não leria o teclado com o painel na bandeja.
- Tela desenhada em imagem nos dois temas, com fundo sintético.

**Não verificado:** dois ou mais monitores de verdade, escalas diferentes entre eles, envio real ao Claude ou ChatGPT depois de fechar a sobreposição e leitor de tela. Sem revisão independente, porque o Codex está sem créditos.

## 0.18.5

- 300 testes da biblioteca e 114 do aplicativo passaram; clippy limpo no Windows e na checagem do Mac.
- Colagem real em uma janela própria (`pastes_at_once_and_gives_the_clipboard_back`): texto longo com acentos e emoji chegou inteiro, sem letras digitadas, com um Enter, e texto e imagem copiados antes voltaram.
- Caixas testadas com mouse e teclado em 320, 768 e 1280 pontos e escalas de 100%, 125% e 150%; desenhadas em imagem com 360 e 768 pontos nos dois temas.

**Não verificado:** envio ao T3 Code, Claude, ChatGPT e terminais reais; reconhecimento do T3 Code por voz; laptop físico; Mac em uso. Não há versão para celular ou tablet.

## 0.19.0, versão pública

- Sem arquivo, o modo aparece desligado, sem programa e sem envio autorizado; ligado sem programa, avisa que falta escolher. Coberto por `without_a_file_it_starts_off_and_sends_nothing`.
- 301 testes da biblioteca e 114 do aplicativo passaram; clippy limpo no Windows e na checagem do Mac.
- Conteúdo ainda não publicado conferido: sem chaves, e-mail ou caminhos pessoais.

**Não verificado:** os mesmos pontos da 0.18.5, e o instalador num PC limpo.
