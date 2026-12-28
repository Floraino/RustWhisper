# Estado do RustWhisper

| Fase | Situação | Próximo passo |
|---|---|---|
| [01 — Motor local](01-motor/REVIEW.md) | Concluída | Motor liberado após cinco minutos em repouso |
| [02 — Ditado no Windows](02-ditado/REVIEW.md) | Prévia pronta, aguardando Pedro | [Teste manual com microfone e editor](../GUIA.md#primeiro-teste) |
| [03 — Ao vivo](03-ao-vivo/REVIEW.md) | Integrada em 0.2.0 | Validar voz e teclado físicos com Pedro |
| [04 — Painel](04-painel/REVIEW.md) | Prévia instalada, aguardando Pedro | [Testar bolinha, atalho, revisão e editores](../GUIA.md#primeiro-teste) |
| [05 — Interface](05-interface/REVIEW.md) | Integrada em 0.3.0 | Conferir painel, busca e bolinha no uso diário |
| [06 — Estatísticas](06-estatisticas/REVIEW.md) | Prévia 0.3.0 instalada | Avanço autorizado por Pedro |
| [07 — Dicionário e correção](07-dicionario/REVIEW.md) | Prévia 0.4.0 instalada | Reabrir após Sair na bandeja e [testar os atalhos](../GUIA.md#dicionário-e-atalhos-de-voz) |
| [08 — Modelos e retenção](08-modelos/REVIEW.md) | Prévia 0.5.0 instalada | Avanço autorizado por Pedro |
| [09 — Notas e importação](09-notas/REVIEW.md) | Prévia 0.6.0 instalada | Reabrir após Sair na bandeja e [conferir Notas](../GUIA.md#notas-e-importação) |
| [10 — Chat com fontes](10-chat/REVIEW.md) | Prévia 0.7.0 instalada | Sair pela bandeja, reabrir e [testar o chat](../GUIA.md#chat-com-fontes) |
| [11 — Reuniões](11-reunioes/REVIEW.md) | Prévia 0.8.0 instalada | Sair na bandeja, reabrir e [conferir microfone e áudio do PC em chamada autorizada](../GUIA.md#reuniões) |
| [12 — Inteligência de reuniões](12-inteligencia/REVIEW.md) | Prévia 0.9.0 instalada | Avanço solicitado. Sem retorno do teste manual [da chamada](../GUIA.md#reuniões) e [da revisão da reunião](../GUIA.md#depois-da-reunião) |
| [13 — Backup e restauração](13-backup/REVIEW.md) | Prévia 0.10.0 instalada | Avanço solicitado. Sem retorno do teste manual da [prévia de backup](../GUIA.md#backup-e-restauração) |
| [14 — macOS](14-macos/REVIEW.md) | Prévia 0.11.0 em código, teste físico pendente | Checkpoint 13–14. [Montar no Mac e testar ditado, chamada e backup nos dois sentidos](../../MACOS.md) |
| [15 — Modo econômico](15-economia/REVIEW.md) | Incluída na prévia 0.13.1 do Windows | [Conferir o ditado e o painel de consumo](../GUIA.md#modo-econômico-e-ia-de-texto) |
| [16 — Arquivos em Notas](16-arquivos/REVIEW.md) | Prévia 0.13.1 com cortes por pausa instalada no Windows | Checkpoint 15–16. [Testar escolher, arrastar e cancelar um arquivo](../GUIA.md#transcrever-arquivos-em-notas) |
| [17 — Nemotron ao vivo](17-nemotron/REVIEW.md) | Prévia 0.14.0 instalada no Windows | Conferir prévia na bolinha, colagem e comparação com microfone físico. Código preparado para Mac com Whisper |
| [18 — Links em Notas](18-links/REVIEW.md) | Prévia 0.15.0 instalada no Windows, sessão anterior preservada | Checkpoint 17–18. Sair pela bandeja e reabrir para testar ditado e [links em Notas](../GUIA.md#transcrever-links-em-notas) |
| [19 — Tom por aplicativo](19-tom/REVIEW.md) | Prévia 0.16.0 instalada no Windows, IA de texto só por API | Testada por Pedro no Windows e arquivos do Ollama apagados. Falta executar no Mac |
| [20 — Instalador do Windows](20-instalador/REVIEW.md) | Corrigido na 0.17.1 após revisão, ensaiado em pasta isolada, não publicado | Testar num PC sem ferramentas de programação |
| [21 — Idioma da fala](21-idiomas/REVIEW.md) | Versão 0.17.0 publicada no GitHub | Instalar, testar com microfone e conferir outros idiomas com quem os fala |
| [22 — Símbolo do programa e volta ao destino](22-destino/REVIEW.md) | Versão 0.18.0 gerada, não publicada | Pedro testar no Claude, ChatGPT e navegador |
| [Modo Dev](modo-dev/REVIEW.md) | Público na versão 0.19.0, desligado no início | Pedro testar envio real no T3 Code, Claude e ChatGPT |

## Log

- 2026-12-27 — Versão 0.19.0: Modo Dev visível para todos e desligado no início (ADR 0024), junto com a fase 22 e as correções do instalador. Publicação no GitHub autorizada por Pedro.
- 2026-12-27 — Modo Dev 0.18.5: apps e páginas à escolha, T3 Code na lista, caixas de marcar novas em todo o aplicativo e Enviar colando de uma vez (ADR 0023). Só no ramo local.
- 2026-12-27 — Modo Dev 0.18.4: desfoque da sobreposição mais leve e véu mais claro, a pedido de Pedro. Só no ramo local.
- 2026-12-27 — Modo Dev 0.18.3: conferência em sobreposição central com fundo desfocado, enviada só por **Enviar** ou Enter. Só no ramo local.
- 2026-12-27 — Modo Dev 0.18.2 com mil palavras contadas em pedidos reais, categorias, exemplos, pesquisa e filtro. Só no ramo local. Ver `modo-dev/SPEC.md`.
- 2026-12-27 — Modo Dev, versão 0.18.1, só no ramo local `modo-dev`. Não enviar ao GitHub. Passou nos testes automáticos e na revisão independente. Falta o teste de Pedro com voz e GPT. Ver `modo-dev/REVIEW.md`.

- 2026-12-27 — A bolinha mostra o ícone do programa e o texto volta para onde a fala começou. Revisão independente com cinco correções. [Verificação](22-destino/REVIEW.md).
- 2026-12-27 — Corrigidos os achados da revisão no instalador e gerada a 0.17.1. [Provas](20-instalador/REVIEW.md#correções-da-0171).
- 2026-12-27 — Revisão independente das fases 20 e 21 pelo Codex. [Achados conferidos](20-instalador/REVIEW.md#revisão-independente), correções do instalador pendentes. Corrigida a informação de que o idioma podia mudar durante uma reunião.
- 2026-12-22 — Versão 0.17.0 publicada no GitHub a pedido de Pedro.

- 2026-12-22 — Idioma da fala com 23 idiomas e detecção automática nos dois motores. Português e inglês testados com voz sintética. Tom por aplicativo segue só em português do Brasil. [Verificação](21-idiomas/REVIEW.md).
- 2026-12-22 — README e versão 0.16.0 do GitHub em inglês, com a transcrição descrita como global no sistema. A apresentação em português fica em README.pt-BR.md.
- 2026-12-22 — Projeto preparado para o GitHub a pedido de Pedro, com apresentação no README, [guia de uso](../GUIA.md) separado e instalador 0.16.0 como versão pública.
- 2026-12-21 — Instalador do Windows criado com licença MIT. Downloads reais, atualização, reparo e desinstalação passaram em pasta isolada. Medida a RAM dos motores, 169 MiB no Nemotron e 299 MiB no Whisper. [Verificação](20-instalador/REVIEW.md).

- 2026-12-21 — Pedro decidiu abrir o código do RustWhisper e não criar nuvem própria.

- 2026-12-21 — Pedro testou a 0.16.0, informou que funcionou e autorizou a exclusão. Apagadas as pastas `ollama` e `ollama-models` do RustWhisper, só com Ollama e Qwen3 4B, e liberados 4,6 GB. As versões 0.15.0 e anteriores perdem a IA local de texto se forem abertas.

- 2026-12-21 — Prévia 0.16.0 instalada com tom por aplicativo e sem o modelo local de texto. Passaram 392 testes Rust, incluindo motores, rede e mídia sintética. O Codex ficou sem créditos, e a revisão independente foi feita por outro agente. Pendentes serviço real, microfone físico e Mac. [Verificação](19-tom/REVIEW.md).

- 2026-12-21 — Pedro aprovou a retirada do modelo local de texto e o tom por aplicativo. A nuvem própria fica para outra fase. [Decisão](../decisions/0019-tom-e-texto-por-api.md) e [execução](19-tom/PLAN.md).

- 2026-12-21 — Prévia 0.15.0 instalada no Windows com transcrição local de links diretos e YouTube. Passaram 399 testes Rust distintos, incluindo download HTTPS real de um WAV sintético e áudio público do YouTube. Pacote Mac e testes de preparação conferidos. A sessão anterior permaneceu aberta. [Verificação](18-links/REVIEW.md).

- 2026-12-21 — Pedro aprovou links HTTPS diretos e YouTube público em Notas. Um link por vez, até duas horas ou 500 MB. A mídia temporária é removida e o endereço completo fica fora da nota. [Decisão](../decisions/0018-transcrever-links.md) e [execução](18-links/PLAN.md).

- 2026-12-21 — Prévia 0.14.0 instalada com Nemotron no ditado e alternância para Whisper. Passaram 383 testes Rust, incluindo o ditado sintético com os dois motores, o teste da bolinha e os testes dos arquivos e reuniões. ZIP de código para Mac conferido. [Verificação](17-nemotron/REVIEW.md).

- 2026-12-21 — Pedro confirmou o Nemotron como padrão no ditado do Windows, com Whisper disponível, comparação por gravação já guardada e recuperação com o mesmo motor. [Decisão](../decisions/0017-nemotron-local.md) e [execução](17-nemotron/PLAN.md).

- 2026-12-21 — Cortes por pausa instalados com a versão 0.13.1. Passaram 373 testes Rust e o motor nativo. O download do Tiny ficou fora da repetição por falta de resposta. Conferidos os 195 arquivos do ZIP e a checagem para Apple Silicon. [Ensaio no PC](../research/16-nemotron-vs-turbo.md) com 12 amostras sintéticas de português, tempo, erros de palavras, RAM e VRAM.

- 2026-12-21 — Fase 16 instalada com a cópia 0.12.0 preservada. Notas agora aceita áudio e vídeo local com horários, progresso e cancelamento. Os 372 testes Rust passaram, incluindo transcrição sintética em oito formatos. Passaram o motor nativo, a checagem de tipos para Apple Silicon e os testes do ZIP do Mac. Aguardando teste manual das fases 15 e 16 e execução física no Mac. [Resultados e limites](16-arquivos/REVIEW.md).

- 2026-12-21 — Pedro confirmou os formatos, a nota automática com horários, o limite de duas horas, o cancelamento e a validação primeiro no Windows. Conferidos o código do Handy em `v0.10.3` e o OpenWhispr na revisão `34ff0ff1`. [Decisão](../decisions/0016-arquivos-locais.md) e [execução](16-arquivos/PLAN.md).

- 2026-12-21 — Fase 15 instalada. Mantidas a sessão aberta e a cópia 0.10.0. Na próxima abertura, áudio local e ditado sem Qwen automático. Autorização por destino, opção para texto final, limite pago inicial de US$ 0 e painel de consumo. Passaram 352 testes Rust distintos, três verificações do motor e três testes do instalador. ZIP de código para o Mac conferido. Pendentes microfone físico, provedores reais, cobrança e execução no Mac. [Resultados e limites](15-economia/REVIEW.md).

- 2026-12-21 — Pedro autorizou a fase 15 e confirmou as escolhas de migração, autorização, roteamento, teto e testes. Referência GitHub verificada em `34ff0ff1`. [Decisões](../decisions/0015-modo-economico.md) e [execução](15-economia/PLAN.md).

- 2026-12-21 — O Ollama do RustWhisper identificou apenas `qwen3:4b` em `/api/ps`. Com ele carregado, o Windows mediu 1.452, 566 e 432 MiB de RAM privada residente em três leituras do `llama-server`, com 3.164 MiB de memória dedicada da GPU. Após o prazo de cinco minutos, a lista ficou vazia e o processo encerrou. O motor de voz também já havia encerrado. Restaram 24,7 MiB de RAM privada no RustWhisper e 13,5 MiB no Ollama. Medições pontuais, sem acesso ao conteúdo, mudança de configuração ou chamada de IA externa.

- 2026-12-21 — Fase 14 integrada e ZIP pessoal verificado. Passaram 315 testes Rust em Windows, 13 de lógica Mac isolada e 3 do instalador. Compilação do motor no Windows e testes de protocolo aprovados. Conferência de tipos para Apple Silicon sem compilar as bibliotecas nativas. Aguardando instalação, permissões, uso real no Mac e ida e volta do backup. A instalação do Windows não mudou. [Resultados e limites](14-macos/REVIEW.md).

- 2026-12-21 — Pedro confirmou as cinco escolhas da fase 14. [Decisões](../decisions/0014-macos.md) e [execução](14-macos/PLAN.md). GitHub reconferido em `34ff0ff1`.

- 2026-12-21 — Pedro pediu o avanço para macOS. O GitHub e a referência local do OpenWhispr continuam em `34ff0ff1`. Conferi o [atalho Globo/Fn](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/utils/hotkeys.ts#L197-L205), o [conflito com a função da tecla no sistema](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/resources/macos-globe-listener.swift#L57-L64) e o [requisito de macOS 14.2 para capturar o som dos aplicativos](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/helpers/audioTapManager.js#L39-L42). O [backup atual](../../src/settings.rs#L55-L76) codifica o atalho do Windows. Este ambiente só tem o alvo Rust de Windows instalado. Sem execução no Mac ou alteração do aplicativo nesta rodada.

- 2026-12-21 — Fase 13 instalada com a versão 0.9.0 preservada e a sessão anterior em execução. Arquivo local protegido por senha, áudio opcional, prévia, cópia anterior verificada e restauração com confirmação. Duas revisões independentes, 308 testes Rust e duas verificações nativas aprovados. Perfis fictícios no mesmo PC. Sem acesso ao histórico pessoal. [Detalhes, limites e verificações](13-backup/REVIEW.md).

- 2026-12-21 — Pedro confirmou as quatro escolhas da fase 13. [Decisões registradas](../decisions/0013-backup-portatil.md).

- 2026-12-21 — Pedro pediu o avanço para a fase 13. Conferi novamente a [referência do OpenWhispr](../research/11-reunioes-e-paridade.md#L42) no GitHub em `34ff0ff1`. O backup em nuvem depende de conta e plano. No RustWhisper, a base local inclui gravações com vencimento e a escolha do provedor de ditado, que pode reativar o envio de áudio se já houver uma chave no outro PC. Conferência restrita ao código e à documentação, sem abrir dados pessoais ou alterar o aplicativo.

- 2026-12-21 — Fase 12 entregue no executável local com cópia 0.8.0 verificada e sessão anterior preservada. Separação local de até oito vozes, nomes editáveis, resumo sob demanda, tarefas, modelos pessoais e consulta com horários. O áudio temporário é removido após análise e há limpeza ao reiniciar. Três revisões independentes, 289 testes Rust e duas verificações nativas aprovados. Qwen e Sherpa instalados, dados de teste fictícios, sem captura pessoal. [Detalhes e limites](12-inteligencia/REVIEW.md). Parada para testar as fases 11 e 12 antes da fase 13.

- 2026-12-21 — Pedro aprovou as seis escolhas da fase 12, incluindo modelos locais, áudio temporário e rótulos limitados a cada reunião.

- 2026-12-21 — Pedro pediu a fase 12. O GitHub e a cópia de referência seguem em `34ff0ff`. Conferidos o [uso de áudio temporário para separar vozes](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/helpers/ipcHandlers.js#L23684-L23695), os [controles de participantes](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/components/notes/MeetingSpeakerControls.tsx#L207-L246), o [resumo sob demanda](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/components/notes/NoteEditor.tsx#L866-L904), os [modelos de resumo](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/helpers/builtinActions.js#L152-L198) e a [busca por fala e horário](https://github.com/OpenWhispr/openwhispr/blob/34ff0ff1f924b51e448237483fc3c46e6e3b1b23/src/utils/transcriptEvidence.ts#L166-L219). O RustWhisper 0.8.0 registra a origem do áudio e por padrão descarta os trechos. A consulta desta rodada foi só ao código e à documentação. Sem alteração no aplicativo ou em dados pessoais. Teste manual da fase 11 ainda sem retorno.

- 2026-12-21 — Fase 11 entregue em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe` com cópia 0.7.0 verificada e sessão anterior preservada. Aviso pelo uso externo do microfone, início confirmado, dois canais locais, transcrição progressiva com horários, anotações, recuperação e retenção opcional. Google e Outlook por link iCalendar no cofre. Três revisões independentes, 257 testes Rust, duas verificações nativas e saída de reunião simulada sem perda do registro. Sem microfone, áudio do computador, conta ou histórico pessoal nos testes. A [revisão](11-reunioes/REVIEW.md) detalha limites e testes manuais pendentes. A fase 12 depende de novo alinhamento.

- 2026-12-21 — Pedro confirmou a revisão, a fase 11 e o uso do código público como referência a cada entrega. A detecção pode sugerir uma reunião. Gravar exige confirmação.

- 2026-12-21 — [Revisão das 14 fases](../research/11-reunioes-e-paridade.md) solicitada por Pedro. Conferidos o GitHub na revisão 34ff0ff e o detector da versão publicada 1.12.7. Passaram 184 testes selecionados do OpenWhispr. O aviso de reunião usa sinais de uso do microfone e pode receber contexto de agenda. Registradas as lacunas de envio de arquivos e links, tom por aplicativo e calendários. O RustWhisper permanece na versão 0.7.0. Sem captura real nem implementação da fase 11 antes da confirmação.

- 2026-12-20 — Pedro autorizou seguir para a fase 11. Conferidos o fluxo de reunião do OpenWhispr 1.12.7, a captura de ditados e o armazenamento de notas do RustWhisper. O resultado do teste manual de 09 e 10 continua sem registro. Nenhuma captura iniciada ou base pessoal consultada.

- 2026-12-20 — Fase 10 entregue em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe` com cópia 0.6.0 conferida e processo anterior mantido. Chat local sobre notas e ditados, fontes com data, filtros, histórico e pergunta por voz como rascunho. Cada consulta externa exige prévia e confirmação. Duas revisões independentes, 219 testes aprovados, Qwen3 4B no PC e telas em dois temas. Amostra de 41,03 MiB de memória física privada na bandeja antes de carregar modelos. Sem acesso ao histórico pessoal, microfone real ou chamada paga. Parada para o teste manual de Notas e Chat antes de reuniões.

- 2026-12-20 — Pedro confirmou as cinco escolhas de 10. O chat começa local e cada envio à nuvem exige aprovação na prévia.

- 2026-12-20 — Pedro autorizou avançar para a fase 10. Conferidos o chat do OpenWhispr 1.12.7 e os limites de privacidade das fases 08 e 09. Nenhum dado pessoal foi consultado. O pedido de avanço não confirma o teste manual da versão 0.6.0.

- 2026-12-20 — Fase 09 entregue em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe` com cópia 0.5.0 preservada. Notas com pastas, ditado ao cursor, tarefas, busca e ações locais do Qwen3 4B. Importação opcional com cópia em memória e confirmação. Duas revisões independentes, 176 testes aprovados, temas e busca conferidos, repetição sem duplicatas e totais preservados no perfil de teste. Sem acesso à base pessoal, microfone ou serviço pago. Processo anterior mantido. A fase 10 é o chat sobre notas e ditados com fontes.

- 2026-12-20 — Pedro aprovou as cinco escolhas da fase 09. Importação opcional e separada das estatísticas.

- 2026-12-20 — Pedro autorizou seguir para 09. Iniciado o alinhamento com base no código do OpenWhispr 1.12.7, sem acessar dados pessoais nem presumir o resultado do teste manual.

- 2026-12-20 — Fase 08 entregue em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. Versão 0.4.0 preservada e processo anterior mantido. Oito modelos, limite de inatividade, gravação opcional por 1 a 90 dias, reprodução, comparação local e nuvem opcional com cofre. Gravações e nuvem desligadas por padrão. Revisão independente, 140 testes aprovados, teste de voz artificial do Turbo Q5 ao Tiny e verificação do executável. Corrigida a espera ativa do painel oculto. Na amostra de início na bandeja, 40,83 MiB de memória física privada. Sem uso de base pessoal, microfone nem serviços pagos. Parada para Pedro testar antes de 09.

- 2026-12-20 — Pedro aprovou as cinco escolhas da fase 08. Gravações e nuvem começam desligadas.

- 2026-12-20 — Fase 07 entregue em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. Cópia 0.3.0 preservada e sessão anterior mantida. Dicionário, correções, snippets, consulta ao original e revisão local opcional pelo Qwen3 4B. Revisões independentes de código e de interface. 110 testes passaram com dados sintéticos. Amostra em repouso de 40,79 MiB de memória física privada. Para várias linhas em campos incompatíveis, o app oferece revisão e cópia. Voz real e editores externos ainda precisam de teste manual.

- 2026-12-20 — Pedro aprovou avançar e confirmou as quatro escolhas de 07, incluindo a instalação do modelo de correção. Testes de voz pessoal continuam fora da automação.

- 2026-12-20 — Fases 05 e 06 em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. Versão 0.2.0 preservada. Interface do OpenWhispr 1.12.7 adaptada em Rust com Noto Sans, bolinha, avisos, busca, estatísticas e início opcional na bandeja. Revisões de código, imagens e movimento concluídas. 75 testes passaram. A amostra instalada mediu 50,47 MiB de memória física privada em repouso. Não houve captura de voz pessoal, acesso ao histórico real ou alteração da inicialização. Parada para teste manual antes de 07 e 08.

- 2026-12-20 — Pedro aprovou avançar com a referência direta do OpenWhispr. O ADR 0003 registra a nova ordem e a mudança visual.

- 2026-12-20 — Fases 03 e 04, prévia 0.2.0 em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`, anterior em `RustWhisper-0.1.0.exe`. Prévia parcial, barra integrada, controle flutuante animado, revisão, Colar, Enviar com Enter, bandeja e atalho configurável. 55 testes passaram e a amostra em repouso mediu 53,1 MiB de memória física privada. Correções de foco, área de envio, teclas, queda do motor e encerramento com painel oculto. Sem entrada em editor real ou uso do microfone. Parada para teste manual de Pedro.

- 2026-12-20 — Pedro avaliou a prévia e aprovou as mudanças para 03 e 04 com três referências. A validação do microfone e da inserção em editores permanece pendente.

- 2026-12-20 — Fase 02, executável em `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. Passaram 28 testes. Memória privada em repouso de 39,94 MiB. Seguimos no primeiro ponto de teste manual. Não houve captura de voz pessoal nem inserção em outro aplicativo durante o desenvolvimento.

- 2026-12-20 — Fase 01, placa de vídeo e reconhecimento verificados com frase artificial. Carga de 743 ms e quatro repetições entre 157 e 189 ms. Fase 02 iniciada durante a espera da liberação por inatividade.

- 2026-12-20 — Escopo confirmado nas duas rodadas. Repositório local iniciado. Sem publicação remota.
