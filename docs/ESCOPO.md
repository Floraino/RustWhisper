# RustWhisper

Pedro quer substituir o OpenWhispr no uso pessoal. Ele dita em outro aplicativo, recebe o texto onde está escrevendo e consegue recuperá-lo e consultá-lo mais tarde. Requisitos confirmados em 20/12/2026.

## Primeira versão útil no Windows 11

- Atalho global configurável para alternar a gravação ou segurar enquanto fala, indicador flutuante animado e inserção automática ao terminar. Evitar envio à janela errada. Idioma principal português brasileiro.
- Histórico pesquisável, cópia e exclusão. Contar palavras ditadas antes de correções, sem registrar digitação no sistema. Totais diários, semanais, mensais e gerais, quantidade, velocidade, tempo poupado estimado, calendário e sequência. Exclusão do texto preserva totais, com opção separada de zerar.
- Aplicativo na bandeja com início automático configurável, identidade própria, organização familiar, interface em pt-BR, teclado, temas claro e escuro.
- Medir latência até a resposta e separar primeira inicialização, modelo descarregado e modelo pronto. Meta de menos de 100 MB em repouso com modelo descarregado e processador quase ocioso. Medir em versão otimizada. A meta não é garantia prévia.

## Evolução aprovada

| Entrega | Conteúdo |
|---|---|
| 01 e 02 | Motor local medido e primeira experiência de ditado real para teste manual |
| 03 e 04 | Prévia ao vivo, bolinha animada, painel integrado, atalho, modos de gravação e bandeja, conforme ADR 0002 |
| 05 e 06 | Interface da referência, busca, estatísticas completas e início opcional no Windows |
| 07 | Dicionário, trocas exatas, atalhos de voz com data e hora, correção opcional por Ollama e histórico com original |
| 08 | Troca de modelos, retenção configurável e provedores externos opcionais |
| 09 e 10 | Notas, importação opcional do OpenWhispr e chat sobre notas e ditados com fontes |
| 11 e 12 | Detecção de reuniões, início confirmado, agenda opcional, microfone e som do PC, indicador, transcrição durante a chamada, separação por voz, resumo, decisões, tarefas e chat com fontes |
| 13 e 14 | Backup completo e restauração entre computadores, versão macOS com integrações e testes próprios |
| 15 | [Modo econômico](decisions/0015-modo-economico.md), IA de texto por escolha, roteamento gratuito e controle local de consumo |
| 16 | [Arquivos locais em Notas](decisions/0016-arquivos-locais.md), transcrição de áudio e vídeo com horários, progresso e cancelamento |
| 17 | [Nemotron no ditado ao vivo](decisions/0017-nemotron-local.md), padrão no Windows instalado, alternância com Whisper e comparação de áudio guardado |
| 18 | [Links em Notas](decisions/0018-transcrever-links.md), download de mídia direta HTTPS e vídeos públicos do YouTube com transcrição local |
| 19 | [Tom por aplicativo e IA de texto por API](decisions/0019-tom-e-texto-por-api.md), sem modelo local de texto |
| 20 | [Instalador do Windows e licença MIT](decisions/0020-instalador-e-licenca.md) |
| 21 | [Idioma da fala](decisions/0021-idiomas.md), escolha ou detecção, com revisão por tom só em português do Brasil |

O quadro define a ordem inicial. Há teste manual de Pedro após cada par de fases. Cada fase maior passa por novo alinhamento antes da implementação. Sem prazo fixo ou servidor pago obrigatório.

Na fase 09, notas têm pastas e subpastas, formatação, tarefas, busca e salvamento automático. É possível ditar no editor, transformar um ditado em nota e pedir ao Qwen3 4B local para resumir, organizar ou melhorar preservando o original. A importação opcional usa prévia e confirmação, preserva textos e datas, evita duplicatas e mantém as estatísticas separadas. Não traz áudio, contas nem chaves.

Na fase 10, o chat inclui os importados, permite filtrar por período, pasta ou nota e abre as fontes. Conversas locais podem ser pesquisadas, arquivadas e excluídas. Perguntas ditadas são rascunhos fora do histórico de ditados. Ver ADR 0010 para a autorização de cada envio à nuvem.

Na fase 11, acompanhar o uso do microfone por outros aplicativos para oferecer uma reunião, com integração opcional de agendas Google e Microsoft. Iniciar somente após confirmação. Ver [ADR 0011](decisions/0011-reunioes-locais.md). Pedro aprovou também completar as lacunas registradas na [comparação das fases](research/11-reunioes-e-paridade.md), incluindo arquivos e links, tom por aplicativo e modelos de nota, preservando a privacidade local. Conferir o código de referência a cada fase.

Na fase 12, Pedro confirmou modelos locais para separar até oito vozes por reunião, uso temporário do áudio, correção de nomes e junção de pessoas, resumo a pedido, decisões, tarefas, cinco modelos predefinidos e modelos próprios, perguntas com trechos e horários. Ver [ADR 0012](decisions/0012-inteligencia-local.md).

Na fase 13, Pedro confirmou arquivo protegido por senha, gravações opcionais, prévia e substituição com cópia de segurança. Levar conteúdo, estatísticas, atalhos e preferências portáteis. Manter permissões e integrações no computador de destino. Ver [ADR 0013](decisions/0013-backup-portatil.md).

Na fase 14, levar o mesmo aplicativo ao Mac com Apple Silicon e macOS 14.2 ou mais recente. Instalação pessoal, ditado com Globo/Fn, reuniões confirmadas e troca manual de backup entre os sistemas. Ver [ADR 0014](decisions/0014-macos.md).

Na fase 19, Pedro retirou o modelo local de texto por causa do peso. Onde as fases 07, 09, 10 e 12 citam Qwen ou Ollama, vale a IA por API autorizada. A voz continua local. O RustWhisper será de código aberto e não terá nuvem própria. Cada pessoa usa a própria chave.

## Dados

SQLite fora do OneDrive. Textos e notas persistem até exclusão. Quando a retenção de áudio estiver ativa, os prazos iniciais serão 7 dias para ditados e 30 para reuniões, configuráveis. Gravar ditados é opcional e começa desligado. Na fase 08 o prazo vai de 1 a 90 dias. É possível ouvir e refazer a transcrição no PC. Backup manual entre dispositivos antes de sincronização automática futura. Não copiar chaves em backups.

Nuvem só por escolha explícita por recurso, com indicação do que é enviado e de possíveis custos. O chat deve citar os registros usados e indicar quando faltarem evidências. Gravação de reuniões depende de ação consciente e aviso sobre captura de sons de outros aplicativos.

Sem conta, planos comerciais, equipe, celular ou monitoramento de digitação. Referência de comportamento em [OpenWhispr 1.12.7](https://github.com/OpenWhispr/openwhispr/tree/34ff0ff1f924b51e448237483fc3c46e6e3b1b23).
