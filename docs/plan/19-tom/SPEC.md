# 19 — Tom por aplicativo e IA de texto por API

O ditado chega com o jeito de escrever do lugar onde vai ser usado, sem um modelo de texto pesado no computador. [Decisão](../../decisions/0019-tom-e-texto-por-api.md).

## Critérios de aceite

1. Quatro tons, com esta configuração inicial, alterável por aplicativo em Configurações.

   | Tom | Destinos |
   |---|---|
   | Formal | Outlook e Gmail |
   | Casual | WhatsApp, Telegram e Discord |
   | Neutro | Teams, Slack, Word e tudo que não for reconhecido |
   | Sem alteração | Editores de código e terminais |

2. Em navegadores, reconhecer Outlook, Gmail, WhatsApp, Telegram, Discord, Teams e Slack pelo título. Um assunto de e-mail ou uma pesquisa que cite outro serviço não muda o tom. Site desconhecido usa Outros aplicativos. Se o sistema não informar o programa ou o título, o ditado segue sem envio. No Edge o nome livre do perfil entra no título, então uma página “WhatsApp - Site” sem perfil pode ser confundida.
3. Sem alteração não faz nenhum pedido à API.
4. O pedido leva só o texto e a instrução do tom. Nome do aplicativo e título nunca entram no pedido, no banco ou em mensagens.
5. Recusar a resposta que altere números, datas, links, e-mails, negações, nomes no meio da frase ou termos do dicionário, que venha fora do formato ou sem relação com o ditado. Nesse caso, em falha, demora ou falta de internet, usar o texto original com aviso.
6. Qwen e Ollama saem do ditado, chat, notas, reuniões, medição de memória, instaladores e guias. Sem destino configurado, a tela explica onde escolher.
7. A preferência antiga de correção local não autoriza envio à nuvem.
8. Separação de vozes e links do YouTube continuam funcionando.

## Casos de borda

- Ditado em nota do próprio app ou sem destino usa Outros aplicativos. Pergunta por voz nunca é enviada automaticamente.
- Trocar de janela durante a fala continua bloqueando a inserção.
- Tons não entram no backup portátil. O arquivo de backup mantém o formato atual.

## Fora de escopo

Nuvem própria, tons personalizados, aplicativos fora da lista com tom individual, envio de áudio, exclusão automática dos arquivos do Ollama.
