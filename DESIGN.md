---
name: "RustWhisper"
description: "Ditado em português com painel nativo e controle flutuante no Windows."
colors:
  mint: "#71eec6"
  ink: "#111f23"
  peach: "#ff9a80"
  panel: "#151a20"
  surface: "#20272e"
  text: "#f2f6f8"
  muted: "#a5b1bd"
  border: "#313941"
  button: "#2d363f"
  button-hover: "#3c4a52"
  panel-light: "#f4f8f8"
  surface-light: "#ffffff"
  accent-light: "#007057"
  muted-light: "#4f5e64"
  border-light: "#d6e0e0"
  overlay: "#1d222a"
  overlay-text: "#f9fbff"
  overlay-mint: "#73efc4"
  overlay-ink: "#152526"
  cyan: "#74d8ff"
typography:
  status:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "28px"
    fontWeight: 600
  total:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "24px"
    fontWeight: 600
  preview:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "19px"
    fontWeight: 400
  entry:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "17px"
    fontWeight: 400
  tab:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "16px"
    fontWeight: 600
  body:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "16px"
    fontWeight: 400
  label:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "15px"
    fontWeight: 600
  key:
    fontFamily: "Segoe UI, sans-serif"
    fontSize: "14px"
    fontWeight: 600
  overlay-text:
    fontFamily: "Segoe UI, Arial, sans-serif"
    fontSize: "21px"
    fontWeight: 600
  overlay-action:
    fontFamily: "Segoe UI, Arial, sans-serif"
    fontSize: "16.5px"
    fontWeight: 600
rounded:
  key: "6px"
  button: "8px"
  entry: "14px"
  action: "16px"
  expanded: "19px"
  orb: "23px"
spacing:
  horizontal: "8px"
  vertical: "5px"
  margin-small: "20px"
  margin: "37px"
components:
  button:
    backgroundColor: "{colors.button}"
    textColor: "{colors.text}"
    typography: "{typography.label}"
    rounded: "{rounded.button}"
    padding: "7px 14px"
  button-hover:
    backgroundColor: "{colors.button-hover}"
  tab-active:
    textColor: "{colors.mint}"
    typography: "{typography.tab}"
    height: "36px"
  mic:
    backgroundColor: "{colors.mint}"
    textColor: "{colors.ink}"
    size: "84px"
  mic-recording:
    backgroundColor: "{colors.peach}"
  entry:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    typography: "{typography.entry}"
    rounded: "{rounded.entry}"
    padding: "14px 19px"
  key:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    typography: "{typography.key}"
    rounded: "{rounded.key}"
    height: "26px"
  orb:
    textColor: "{colors.overlay-text}"
    size: "46px"
    rounded: "{rounded.orb}"
  paste:
    textColor: "{colors.overlay-text}"
    typography: "{typography.overlay-action}"
    width: "64px"
    height: "32px"
    rounded: "{rounded.action}"
  send:
    backgroundColor: "{colors.overlay-mint}"
    textColor: "{colors.overlay-ink}"
    typography: "{typography.overlay-action}"
    width: "86px"
    height: "32px"
    rounded: "{rounded.action}"
---

# RustWhisper

## Overview

**Ditado no canto da tela**

A voz ocupa o centro do painel. O microfone e a onda ficam na mesma linha, acima do estado do ditado. Em outro aplicativo, a bolinha se abre para dentro da área útil e mantém o texto perto dos controles.

A cor indica a ação disponível. O desenho e o rótulo também mudam para que seja possível acompanhar o ditado com as animações desativadas.

- Cabeçalho integrado com três abas e seleção sublinhada.
- Microfone central entre duas ondas e medidor compacto no controle flutuante.
- Prévia legível sobre grafite, com ações na parte inferior.

## Colors

A menta destaca o microfone e a seleção. No tema claro, o verde profundo realça o texto ativo sobre o fundo claro. O pêssego marca a gravação no painel.

O controle flutuante mantém fundo grafite nos dois temas. Um aro ciano aparece ao passar o ponteiro. O branco destaca a fala e a menta separa **Enviar** de **Colar**.

## Typography

O painel usa Segoe UI regular para a leitura e seminegrito para os controles, os totais e o estado do ditado. O histórico exibe o horário em corpo menor que a frase. A prévia flutuante usa Segoe UI Semibold, com alternativas Segoe UI e Arial. As linhas ficam a 23 unidades de distância.

## Layout

As medidas representam unidades lógicas antes da escala do Windows. A janela abre em 840 × 660 e admite 470 × 470. Abaixo de 645 de largura, as abas passam para uma segunda linha e o cabeçalho cresce de 63 para 99. Até 600, as margens laterais usam a medida compacta. Os totais ocupam três colunas.

A janela flutuante ocupa 68 × 68 em repouso e 440 × 190 aberta, incluindo a margem de 11 para a sombra. A posição inicial é o canto inferior direito. A janela respeita a área útil ao crescer nos quatro cantos.

## Elevation & Depth

O painel separa conteúdo e fundo por tom e linhas finas. O controle flutuante ganha uma sombra desenhada em cinco camadas, com deslocamento vertical de 3 unidades. A opacidade da base aumenta de 211/255 para 241/255 durante a abertura.

## Shapes

O disco se expande em um retângulo arredondado. Os botões de ícone são circulares. As áreas de clique de **Colar** e **Enviar** acompanham as extremidades curvas. Cada entrada do histórico tem cantos mais suaves que os botões internos.

## Components

- **Cabeçalho.** A aba ativa recebe um traço de 3 unidades que desliza entre Ditado, Histórico e Preferências. O título serve para arrastar a janela.
- **Gravação.** O microfone vira um quadrado para parar. Três pontos indicam a finalização e uma marca de confirmação identifica a revisão. Durante a fala, a onda responde ao áudio.
- **Controle flutuante.** O clique começa o ditado. O arrasto reposiciona a bolinha. A prévia acompanha as quatro últimas linhas. Na revisão, a roda do mouse percorre o texto desde o início. Ações sem destino ficam atenuadas e a dica orienta a copiar.
- **Histórico.** A confirmação de exclusão ocupa o lugar das ações da entrada. A cópia muda o rótulo para “Copiado” por 1,5 segundo.
- **Preferências.** O modo de gravação e o tema usam seletores de duas opções. Quatro miniaturas da tela mostram os cantos disponíveis.

## Do's and Don'ts

### Do

- Mantenha os nomes das ações em português e o contorno de foco no painel.
- Preserve os botões, o texto e o nível do áudio com movimento reduzido.

### Don't

- Não transforme arrasto em início de gravação.
- Não associe Enter a Colar nem permita envio para um destino que perdeu o foco.
