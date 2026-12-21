---
name: "RustWhisper"
description: "Ditado em português com painel nativo e controle flutuante no Windows."
colors:
  blue: "#4577e9"
  blue-base: "#3464d6"
  blue-hover: "#3d6fe0"
  accent: "#9cbeff"
  selected: "#1e232e"
  panel: "#0f0f0f"
  surface: "#1a1a1a"
  text: "#ffffff"
  muted: "#a3a3a3"
  border: "#303030"
  divider: "#262626"
  button: "#202020"
  button-hover: "#2f2f2f"
  button-active: "#343434"
  accent-light: "#2e58b1"
  selected-light: "#e5edff"
  panel-light: "#ffffff"
  surface-light: "#f5f5f5"
  text-light: "#141414"
  muted-light: "#5b5b5b"
  border-light: "#dbdbdb"
  divider-light: "#e3e3e3"
  orb-border: "#3d3d3d"
  orb-glow: "#38bdf8"
  alert: "#de3b3d"
typography:
  title:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "20px"
    fontWeight: 700
  section:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "18px"
    fontWeight: 700
  banner:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "18px"
    fontWeight: 500
  total:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "29px"
    fontWeight: 500
  total-small:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "24px"
    fontWeight: 500
  preview:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "17px"
    fontWeight: 400
  entry:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "16px"
    fontWeight: 400
  body:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "14px"
    fontWeight: 400
  label:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "14px"
    fontWeight: 500
  nav:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "13.5px"
    fontWeight: 500
  time:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "13px"
    fontWeight: 400
  caption:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "12px"
    fontWeight: 400
  overlay-text:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "21px"
    fontWeight: 500
  overlay-action:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "16.5px"
    fontWeight: 500
  overlay-notice:
    fontFamily: "Noto Sans, sans-serif"
    fontSize: "18px"
    fontWeight: 500
rounded:
  nav: "6px"
  button: "7px"
  metric: "10px"
  panel: "12px"
  card: "14px"
  action: "16px"
  selector: "19px"
  pill: "20px"
  expanded: "24px"
spacing:
  horizontal: "8px"
  vertical: "5px"
  margin-small: "16px"
  margin: "24px"
components:
  button:
    backgroundColor: "{colors.button}"
    textColor: "{colors.text}"
    typography: "{typography.label}"
    rounded: "{rounded.button}"
    padding: "6px 13px"
  button-hover:
    backgroundColor: "{colors.button-hover}"
  button-active:
    backgroundColor: "{colors.button-active}"
  start:
    backgroundColor: "{colors.blue-base}"
    textColor: "{colors.text}"
    typography: "{typography.label}"
    width: "106px"
    height: "40px"
    rounded: "{rounded.pill}"
  shortcut:
    typography: "{typography.label}"
    width: "130px"
    height: "40px"
    rounded: "{rounded.pill}"
  nav-active:
    backgroundColor: "{colors.selected}"
    typography: "{typography.nav}"
    width: "176px"
    height: "32px"
    rounded: "{rounded.nav}"
  search:
    textColor: "{colors.text}"
    typography: "{typography.entry}"
    height: "32px"
  selector:
    backgroundColor: "{colors.divider}"
    typography: "{typography.nav}"
    rounded: "{rounded.selector}"
    height: "38px"
    padding: "4px"
  entry:
    textColor: "{colors.text}"
    typography: "{typography.entry}"
    padding: "10px 16px"
  metric:
    textColor: "{colors.text}"
    typography: "{typography.total}"
    rounded: "{rounded.metric}"
    height: "116px"
  orb:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.muted}"
    size: "40px"
    rounded: "{rounded.pill}"
  overlay:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.text}"
    typography: "{typography.overlay-text}"
    width: "416px"
    height: "166px"
    rounded: "{rounded.expanded}"
  paste:
    backgroundColor: "{colors.divider}"
    textColor: "{colors.text}"
    typography: "{typography.overlay-action}"
    width: "64px"
    height: "32px"
    rounded: "{rounded.action}"
  send:
    backgroundColor: "{colors.blue-hover}"
    textColor: "{colors.text}"
    typography: "{typography.overlay-action}"
    width: "86px"
    height: "32px"
    rounded: "{rounded.action}"
  send-hover:
    backgroundColor: "{colors.blue-base}"
---

# RustWhisper

## Overview

**Ditado no canto da tela**

A bolinha fica perto do aplicativo em uso. Quando o ditado começa, ela se abre para dentro da tela. A onda mostra o nível da voz, as ações ficam na base e o texto aparece acima delas.

O painel segue a referência visual do OpenWhispr 1.12.7. A faixa de ditado ocupa o topo do Início. Logo abaixo, o histórico agrupa as frases por dia e o resumo mostra a atividade de hoje. O Dicionário reúne grafias, correções e atalhos de voz.

- Preto neutro no painel e azul nas ações, no foco e na atividade.
- Noto Sans para ler o ditado, conferir horários e comparar totais.
- Menu lateral recolhível e busca pelo teclado com Ctrl+K por padrão.

## Colors

- **Azul de ação** marca o ícone da página atual, o foco, a onda do painel e o botão Enviar. Começar usa uma base azul mais escura e um brilho na parte superior.
- **Preto neutro** ocupa o painel. O fundo da lateral e da busca é um pouco mais claro. Texto branco destaca as frases. Cinza distingue horários e dicas.
- **Tema claro** usa fundo branco, lateral cinza-clara e texto quase preto. Os links usam azul mais escuro. A bolinha, a prévia e os avisos acompanham o tema.
- **Atividade** usa cinza para dias sem palavras e quatro intensidades de azul proporcionais ao dia de maior contagem. O aviso de falha combina um ícone vermelho com a mensagem.

## Typography

O aplicativo inclui Noto Sans Regular, Medium e Bold. É a alternativa às fontes comerciais da referência. As medidas em px representam unidades lógicas antes da escala do Windows.

- **Leitura.** A frase do histórico e o campo de busca usam Regular 16. A prévia do painel sobe para 17. Os horários usam 13 e as legendas dos totais usam 12.
- **Hierarquia.** A saudação usa Bold 20 e as seções das configurações usam Bold 18. A faixa de ditado usa Medium 18, os botões usam Medium 14 e a navegação ativa usa Medium 13,5.
- **Totais.** A primeira linha de estatísticas usa Medium 29 quando há espaço. Os demais números usam Medium 24.
- **Controle flutuante.** A prévia usa Medium 21, com 24 entre linhas. Os avisos usam Medium 18, com 20 entre linhas.

## Layout

A janela abre em 1192 × 800 e admite 490 × 480. A moldura externa mede 8, a lateral mede 192 e a barra de título integrada tem altura 48. Abaixo de 775 de largura da janela, o menu começa recolhido e se sobrepõe ao conteúdo quando aberto.

O corpo fica centralizado e mede até 976. As margens laterais passam de 24 para 16 quando o painel interno tem menos de 695 de largura. As outras mudanças dependem do espaço disponível em cada área.

| Área | Largura disponível | Adaptação |
|---|---|---|
| Início | A partir de 810 | O resumo diário ocupa 32,8% da largura, à direita do histórico. Abaixo disso, fica depois da lista. |
| Faixa de ditado | Abaixo de 760 | Os botões descem e a altura passa de 100 para 144. |
| Configurações | Abaixo de 740 | As três categorias passam da lateral para o topo da caixa. |
| Dicionário | Abaixo de 765 | A ilustração à direita sai da área de introdução. A entrada de palavras usa uma dica curta em janelas estreitas. |
| Estatísticas | Abaixo de 610 | Os cinco totais passam de duas fileiras para três, com dois, dois e um cartão. |

A bolinha de 40 fica em uma janela transparente de 64 × 64. Aberta, a janela mede 440 × 190 e reserva 12 de cada lado para a sombra. A posição escolhida orienta o crescimento nos quatro cantos da área útil.

## Elevation & Depth

Linhas de uma unidade separam painel, grupos por dia e totais. Ao abrir uma caixa de diálogo, o fundo escurece e a caixa ganha opacidade. A bolinha projeta uma sombra de duas unidades para baixo. Na prévia aberta, cinco camadas de sombra se deslocam três unidades para baixo.

## Shapes

O painel interno e os diálogos têm raio 12. O histórico agrupa as frases do mesmo dia em uma única moldura de raio 14. Os totais usam raio 10 e o calendário usa 16. A bolinha passa de um disco de raio 20 para uma prévia com cantos de raio 24.

## Components

- **Navegação.** Início, Estatísticas e Dicionário ficam no alto da lateral. Configurações e Ajuda ficam na base. O menu desliza em 300 ms. O item atual recebe fundo azulado, ícone azul e texto mais forte.
- **Busca.** A barra integrada abre a pesquisa com um clique ou Ctrl+K. Se Ctrl+K inicia o ditado, a busca usa Ctrl+F. A caixa surge em 200 ms com o cursor no campo. Os resultados usam os mesmos grupos por dia do Início. Esc fecha a caixa.
- **Ditado.** Começar escurece em 150 ms sob o ponteiro e encolhe uma unidade ao pressionar. Alterar atalho usa fundo translúcido. Durante a fala, a faixa dá lugar ao tempo, à onda, à prévia e às ações de revisão.
- **Histórico.** O horário fica à esquerda, com Copiar e Excluir à direita. Uma marca de confirmação substitui o ícone de cópia por cerca de 1,5 s. A confirmação de exclusão aparece na própria linha.
- **Dicionário.** O seletor alterna entre Dicionário e Snippets. A introdução tem raio 24 e exemplos ilustrados. O formulário entra no lugar da lista. O histórico permite abrir a frase original quando houve mudança.
- **Estatísticas.** O seletor alterna entre Hoje, Semana, Mês e Tudo. No calendário de seis meses, as setas percorrem os dias na vertical e as semanas na horizontal.
- **Configurações.** O seletor de tema ou modo de gravação desliza em 150 ms. Quatro miniaturas indicam a posição da bolinha. Os interruptores de correção local e de início com o Windows levam 180 ms para mudar de posição.
- **Bolinha.** Ao passar o ponteiro, um arco azul se ilumina em 220 ms. A abertura dura 645 ms. Primeiro aparece a onda, depois as ações e por fim o texto. O recolhimento dura 280 ms.
- **Prévia flutuante.** As quatro últimas linhas acompanham a fala. Na revisão, a rolagem começa no topo. Sem destino, Colar e Enviar ficam atenuados e a dica orienta a usar Copiar.
- **Avisos.** A mensagem flutuante aparece ao lado da bolinha por 3 a 5 s, conforme o tamanho do texto. O aviso do painel dura 3,5 s. A entrada e a saída levam 200 ms cada.

Com o movimento reduzido no Windows, os controles mudam de estado imediatamente. A onda continua mostrando o nível da voz, sem deslizar. O texto fica visível sem pulsar.

## Do's and Don'ts

### Do

- Mantenha os rótulos em português e o contorno de foco nos controles do painel.
- Preserve o texto, as ações e o nível da voz com o movimento reduzido.
- Mostre a data e a contagem de palavras junto com a cor de cada dia em foco.

### Don't

- Não inicie uma gravação ao arrastar a bolinha.
- Não acrescente Enter ao colar. Apenas Enviar inclui essa tecla.
- Não permita Colar ou Enviar quando o destino perder o foco.
