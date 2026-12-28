# Guia de uso

Voltar para a [apresentação](../README.pt-BR.md).

## Primeiro teste

1. Abra `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. O **X** do painel deixa a bolinha ativa. Um clique direito na bolinha abre **Reuniões**. Para encerrar, clique com o botão direito no ícone da bandeja e escolha **Sair**.
2. Abra uma linha em branco no Bloco de Notas. Use **Ctrl + Alt + F9**, solte as teclas e diga “A reunião começa amanhã às nove horas”. As ondas indicam o nível do microfone. A primeira prévia pode demorar um pouco mais, pois o modelo precisa carregar.
3. Use o mesmo atalho para parar. Confira se o texto aparece uma vez, sem Enter. A prévia mostra trechos recentes, pode mudar e cede lugar ao resultado do áudio completo ao finalizar.
4. Com o cursor no Bloco de Notas, clique na bolinha para ditar. Passe o ponteiro sobre o símbolo da onda à esquerda. O quadrado **Parar e revisar** interrompe o microfone. Role sobre a revisão para ler um texto longo. Use **Colar** para inserir só o texto ou **Enviar ↵** para inserir e pressionar Enter. Em conversas, Enter pode disparar a mensagem. Em terminais, pode executar um comando. Faça o primeiro teste só no Bloco de Notas.
5. Experimente o **X** da bolinha para descartar e confirme que os totais não mudaram. A seta para baixo recolhe o controle sem parar a gravação. Clique no disco para expandir. Os dois quadrados sobrepostos copiam o ditado. O visto na revisão salva no histórico.
6. A bolinha mostra o ícone do programa em foco e, durante a fala, o do programa onde você começou. Num site, aparece o ícone do navegador. Teste mudar de janela enquanto fala: ao colar ou enviar, o aplicativo traz a janela original de volta e escreve nela. Se ela foi fechada, trocou de aba ou de campo, nada é escrito. Use **Copiar** para recuperar o texto. O botão do painel inicia sem destino externo. Com o painel em foco, Esc cancela o ditado.
7. Em **Configurações → Atalhos**, use **Alterar atalho**, pressione a combinação e teste **Alternar** ou **Segurar**. Neste último modo, solte para colar. Em **Preferências**, escolha um canto ou arraste a bolinha. Confira se o modo, a posição, a tecla e o tema persistem ao sair e abrir novamente.
8. Em **Início**, use **Ctrl+K** para pesquisar no histórico inteiro. Se a tecla de ditado já for Ctrl+K, a busca usa **Ctrl+F**. Experimente digitar uma palavra sem os acentos. Esc fecha a busca.
9. Em **Estatísticas**, selecione Hoje, Semana, Mês ou Tudo. A semana começa na segunda-feira. O calendário de seis meses e a sequência são independentes do filtro. Use as setas no calendário para consultar cada dia. O tempo economizado é uma estimativa comparada a digitar 40 palavras por minuto.
10. Se quiser iniciar junto com o Windows, ative **Configurações → Sistema → Iniciar com o Windows**. Por padrão, essa opção fica desligada. Nessa modalidade, o painel começa oculto e o microfone desligado. Abrir novamente o executável mostra o painel. Encerre versões anteriores pela bandeja para evitar conflito de atalhos.

A aparência e as animações seguem o [código do OpenWhispr 1.12.7](https://github.com/OpenWhispr/openwhispr/tree/34ff0ff1f924b51e448237483fc3c46e6e3b1b23), adaptado para Rust. Veja os [créditos do OpenWhispr](../assets/OpenWhispr-LICENSE.txt) e da [Noto Sans](../assets/Noto-LICENSE.txt).

O modo **Ctrl direito** também pode disparar ao copiar ou colar com essa tecla. Um toque muito curto pode passar despercebido. Prefira o atalho padrão se usa esse Ctrl em combinações. O Windows pode recusar teclas reservadas ou ocupadas.

Alguns editores, campos web da mesma janela, jogos e aplicativos com privilégios de administrador podem não aceitar a inserção ou compartilhar o mesmo controle de foco. Verifique o campo antes de enviar. Em sites e aplicativos feitos com tecnologia web, o RustWhisper percebe se a aba mudou, mas não se o cursor foi para outro campo da mesma página. No Mac, trocar de janela ainda bloqueia a inserção.

## Dicionário e atalhos de voz

1. Em **Dicionário**, adicione nomes separados por vírgulas ou cole uma lista com uma palavra por linha. Em **Criar correção**, escreva como a expressão costuma sair e como deve ficar. Experimente trocar “rust whisper” por “RustWhisper”.
2. Em **Snippets**, clique em **Criar snippet**. Em **Quando eu disser**, use “minha assinatura”. Em **Inserir este texto**, escreva duas linhas, com “Até logo” e “Equipe • {{data}} às {{hora}}”. Salve, dite a frase e confira a revisão. O app usa a data e a hora locais no fim da gravação. As duas palavras faladas contam uma vez nas estatísticas.
3. Uma frase só pode ter uma regra. A expressão mais longa tem prioridade. O aplicativo ignora diferenças de maiúsculas, preserva acentos e aplica as regras uma única vez. A prévia ainda pode mudar. As dicas ao Whisper usam até 100 termos recentes, com limite de 550 unidades UTF-16. Frases com vírgulas entram apenas nas regras finais. A sugestão de grafia depende do reconhecimento.
4. O app insere várias linhas diretamente nos campos compatíveis do Windows (Edit e RichEdit). Outros campos, incluindo muitos navegadores, podem exigir **Copiar** na revisão e colagem manual. As regras não leem a área de transferência. Só a ação **Enviar** pede Enter.
5. Para revisar o texto com IA e ajustar o tom, veja [Tom por aplicativo](#tom-por-aplicativo). A opção começa desligada.
6. Se a frase mudar, **Ver original** permite ler e copiar o que o motor reconheceu. A busca considera as duas versões. Excluir apaga as duas juntas. Apagar uma regra não muda ditados anteriores.

## Idioma da fala

Em **Configurações → Voz → Idioma da fala**, escolha o idioma ou **Detectar automaticamente**. A opção começa em **Português (Brasil)** e vale para ditados, notas, arquivos, links, reuniões e perguntas por voz.

- A troca vale a partir da próxima fala. Um arquivo em andamento termina no idioma em que começou. Durante um ditado ou uma reunião a opção fica bloqueada. Encerre para trocar.
- Na detecção automática, falas curtas e a prévia podem sair no idioma errado. Se acontecer, escolha o idioma.
- A correção com tom só funciona em Português (Brasil). Nos outros idiomas, nenhum texto é enviado para revisão.
- Os menus e as respostas da IA continuam em português. O idioma não entra no backup.

## Modelos e gravações

1. Em **Configurações → Voz → Motor do ditado**, escolha **Nemotron** ou **Whisper**. A escolha vale no próximo ditado. O Nemotron lê a fala em partes e atualiza a prévia na bolinha. O Large V3 Turbo Q5 é o modelo inicial do Whisper, que continua disponível para ditados e é usado para arquivos e reuniões. O botão de lixeira só remove modelos Whisper inativos, após confirmação.
2. Em **Voz**, escolha quando liberar a memória do motor local. As opções são 1, 5, 15 ou 30 minutos sem uso. **Nunca** mantém o modelo pronto após o primeiro uso até sair ou trocar de motor. O padrão é 5 minutos.
3. Em **Configurações → Sistema**, ative **Guardar gravações** se quiser ouvir seus ditados. A opção começa desligada. Para ajustar o prazo de 7 dias, arraste ou edite o número entre 1 e 90. Cada novo áudio guarda o prazo escolhido no dia da gravação. Desativar permite apagar os áudios imediatamente ou mantê-los até vencer.
4. Dite uma frase de teste e salve. Em **Início**, use **Transcrever novamente** numa entrada com áudio guardado. Escolha Nemotron ou Whisper Turbo e clique em **Transcrever**. **Cancelar** preserva a entrada atual. **Substituir texto** usa a nova leitura local sem aplicar snippets ou a revisão da IA. As estatísticas ficam iguais. Nada é colado em outro aplicativo.
5. Excluir o ditado apaga também a gravação. O vencimento apaga apenas o áudio. O aplicativo verifica os prazos ao abrir e a cada minuto. Quando o aplicativo está fechado, a limpeza aguarda a próxima abertura.

Se o Nemotron estiver indisponível no Windows, execute `scripts/setup_nemotron.ps1` no PowerShell x64 com Visual Studio Build Tools e o SDK do Windows. O modelo ocupa cerca de 560 MB em disco. O Nemotron mantém o áudio no computador. A configuração de envio de áudio vale quando o motor selecionado é Whisper.

## Modo econômico e IA de texto

A IA de texto funciona só por serviços externos que você escolher e autorizar. Sem isso, o ditado, o dicionário, os atalhos, a busca e a transcrição continuam locais. Correção automática, resumos, sugestões de notas e respostas do chat ficam desligados. O Qwen e o Ollama não são mais usados.

1. Abra **Configurações → IA e consumo** ou **IA** na janela estreita. A RAM é medida a cada dois segundos com o painel aberto. Os valores separam aplicativo e motor de voz. No Windows, a medida é de RAM privada residente. No Mac, a memória residente pode contar páginas compartilhadas mais de uma vez. A memória dedicada da placa de vídeo fica fora da medida.
2. Para usar texto externo, salve uma chave própria em **Nuvem**. Deixe **Enviar áudio** desativado. Em **IA e consumo**, selecione o destino e use **Salvar autorização**. Apagar ou substituir uma chave desfaz a autorização que a utiliza. **Desativar nuvem de texto** revoga a autorização.
3. O [OpenRouter gratuito](https://openrouter.ai/docs/guides/routing/routers/free-router) escolhe o modelo disponível. Preço máximo zero e [filtros de privacidade](https://openrouter.ai/docs/guides/routing/provider-selection) podem impedir a consulta. Para usar a Groq gratuitamente, confirme que a conta está no [plano grátis](https://console.groq.com/docs/billing-faqs). O app depende dessa declaração. Mudanças de plano podem gerar cobrança mesmo com limite local zero. Ao autorizar ambas, só uma resposta HTTP 429 do OpenRouter permite repetir o pedido na Groq. Não há troca para serviço pago.
4. **Corrigir automaticamente meus ditados na nuvem** começa desligado. Ativar e salvar permite enviar o texto final de cada ditado, inclusive dentro de notas, antes da expansão de atalhos. Aplicativos com o tom **Sem alteração** não enviam nada. A prévia e o áudio ficam locais. A pergunta ditada no chat é um rascunho local. A correção tem até três segundos. Se falhar, continuam valendo as regras locais.
5. Para texto pago, salve um teto mensal positivo em dólares e autorize o destino pago. Zero bloqueia as rotas pagas. O app contabiliza tentativas por dispositivo e mês UTC. Antes de enviar, reserva uma estimativa com base no tamanho da entrada e no máximo da saída. O uso informado pelo serviço reduz a reserva ao gasto estimado. Se o custo ficar incerto, a reserva continua até o fim do mês.

O painel usa tarifas de referência de [Groq](https://console.groq.com/docs/model/openai/gpt-oss-120b), [OpenAI](https://developers.openai.com/api/docs/models/gpt-5.4-mini) e [OpenRouter pago](https://openrouter.ai/openai/gpt-5.4-mini). O teto cobre os pedidos de texto pagos deste dispositivo. A fatura pode incluir outras chaves, preços atualizados, tarifas, áudio ou uso em outro computador. Confira os controles do provedor. O consumo fica em `usage.sqlite3`, sem textos, chaves ou áudios. Limite, autorização e consumo ficam fora do backup.

## Tom por aplicativo

Com a correção automática ligada, cada ditado segue o tom do aplicativo em foco quando você começa a falar.

| Tom | Começa em |
|---|---|
| Formal | Outlook e Gmail |
| Casual | WhatsApp, Telegram e Discord |
| Neutro | Teams, Slack, Word e outros aplicativos |
| Sem alteração | Editores de código e terminais |

1. Em **IA e consumo**, escolha um destino, marque **Corrigir automaticamente meus ditados na nuvem** e salve.
2. Em **Configurações → Preferências → Tom por aplicativo**, mude o que quiser. Aplicativos fora da lista usam **Outros aplicativos**.
3. A IA pode tirar vícios de fala, corrigir concordância e trocar palavras. O app recusa a resposta se números, datas, links, e-mails, negações, nomes no meio da frase ou termos do dicionário mudarem. Essa conferência não garante o sentido inteiro. Uma negação pode mudar de lugar na frase sem ser notada. **Ver original** mostra o que você falou.
4. Se a revisão falhar, demorar mais de três segundos ou o ditado passar de 1.500 caracteres, o texto segue sem ela e com o aviso **Sem revisão da IA**.

No navegador, o app lê o título da janela para reconhecer sites como Gmail e WhatsApp Web. A leitura ocorre no início do ditado, só com a correção ligada. O título e o nome do aplicativo não são guardados nem enviados. O serviço recebe o texto e a instrução do tom. Se o sistema não informar qual é o aplicativo, nada é enviado e o ditado segue sem revisão. No Edge, uma página comum com título parecido com “WhatsApp - Site” pode ser confundida com o WhatsApp. Os tons não entram no backup. Abrir uma versão anterior e mudar qualquer preferência nela restaura os tons iniciais, então confira-os ao voltar.

## Modo Dev

Transforma o que você fala num pedido mais claro para uma IA. Só no Windows, com a fala em português ou em detecção automática. Começa desligado.

1. Na tela inicial, em **Modo Dev**, clique em **Ajustar** e marque onde ele funciona. **Adicionar app ou página** mostra as janelas abertas e aceita um nome escrito.
2. Para usar IA, escolha um destino em **IA e consumo** e marque **Enviar minhas falas do Modo Dev a este destino**. Sem isso, o modo usa só a lista do computador.
3. Ligue o modo, coloque o cursor no campo da IA e dite o pedido.
4. Uma janela no centro da tela mostra a mensagem. Edite o texto, desmarque as sugestões que não quiser e use **Enviar** ou Enter. Esc esconde a janela, e **Descartar**, no painel, joga a mensagem fora.

Com a IA autorizada, a fala vai ao serviço assim que você termina de falar, antes da conferência, e isso pode custar. O fundo desfocado é uma imagem da sua tela, que fica só na memória e some ao fechar. No navegador, o app reconhece a página pelo título da aba, que não prova o endereço. **Enviar** cola o texto com Ctrl+V e devolve o que você tinha copiado. As escolhas e as suas palavras ficam em `%LOCALAPPDATA%\RustWhisper\modo-dev.json`, fora do backup do aplicativo.

## Nuvem opcional para áudio

O ditado funciona sem chave. Em **Configurações → Nuvem**, a chave fica no cofre do sistema. A ação **Enviar áudio** é independente e sai do modo econômico. A cobrança de áudio é separada do teto de texto.

Ao ativar [Groq](https://console.groq.com/docs/speech-to-text) ou [OpenAI](https://developers.openai.com/api/docs/guides/speech-to-text), a prévia continua local. Ao parar de falar pelo atalho ou por um controle do ditado, o aplicativo envia o áudio completo ao provedor escolhido, inclusive ao parar para revisar ou atingir o limite da gravação. Isso pode gerar cobrança mesmo que você descarte o texto depois. Cancelar durante a gravação evita o envio. Uma vez iniciado o envio, cancelar interrompe novas leituras, mas os dados já transmitidos podem ter chegado ao serviço.

Se a nuvem falhar, o aplicativo tenta terminar com o modelo local. Para desativar, escolha **Usar só este dispositivo**. Volte à aba do provedor para trocar ou excluir a chave. As gravações salvas e a transcrição de comparação permanecem no PC.

## Notas e importação

1. Clique em **Nova nota** e escreva um título. O corpo aceita títulos, negrito, itálico, listas e tarefas. Ao editar, você vê os sinais do Markdown, como `**texto**`. Em **Prévia**, veja o texto formatado e marque tarefas. O app salva depois de uma pausa de 0,8 segundo e ao trocar de nota ou fechar. O corpo aceita até 2 MiB. Se aparecer um erro, preserve seu texto e tente salvar outra vez.
2. Em **Notas**, use **+ Pasta**, selecione uma pasta e use **+ Subpasta** para criar o segundo nível. O menu acima do título move a nota. Apenas pastas vazias podem ser excluídas. Em janelas estreitas, alterne entre **Biblioteca** e **Editor**.
3. Posicione o cursor no corpo e use o atalho ou **Ditar na nota**. Finalize pelo atalho ou em **Inserir na nota**. **Copiar** apenas copia e salva no histórico. Se o editor já estiver em outra nota, recupere o ditado pelo histórico. Para criar uma nota de um ditado anterior, use o ícone de folha ao lado de **Copiar ditado**. O ditado original permanece no histórico e conta apenas uma vez.
4. **Ctrl+K** pesquisa notas, transcrições e ditados, mesmo sem acentos. Use **Ctrl+F** se Ctrl+K estiver reservado para ditado. Em **IA na nuvem**, escolha **Resumir**, **Organizar em tópicos** ou **Melhorar o texto**. O limite é de 8 KiB. Confira o destino e o texto antes de enviar. Revise o resultado na aba **Sugestão da IA**. A próxima sugestão substitui apenas a anterior.
5. Para importar, encerre o OpenWhispr pela bandeja. Em **Notas → Importar do OpenWhispr**, clique em **Conferir neste PC** ou escolha o arquivo `transcriptions.db` do OpenWhispr 1.12.7. Se usar um arquivo copiado, faça a cópia depois de encerrar o programa. O RustWhisper cria uma cópia temporária em memória e mostra as quantidades e exemplos. Você pode cancelar. Apenas **Confirmar importação** grava os itens.
6. A importação considera uma área pessoal identificável. Contas ou áreas ambíguas bloqueiam a leitura. Registros apagados, compartilhados, incompletos ou de autoria incerta podem ficar de fora. Limites de 512 MiB no arquivo, 100 mil registros e 64 MiB de textos. As datas usam o horário local. Áudios, contas, chaves e estatísticas ficam de fora. Repetir traz registros novos, preserva suas edições e não restaura textos já importados e apagados.

## Transcrever arquivos em Notas

1. Abra **Notas**, selecione a pasta desejada e use **Transcrever arquivo…** ou arraste um arquivo para essa página. Escolha um WAV, MP3, M4A, OGG/Opus, MP4, MOV ou WebM com áudio compatível e até duas horas. Cada vídeo precisa ter uma faixa de áudio que o aplicativo consiga ler.
2. O Whisper usa o modelo local escolhido em **Configurações → Voz**. O app procura pausas próximas de 20 segundos para cortar entre falas e mantém o corte de 20 segundos quando o som é contínuo. Ruído de fundo pode esconder pausas e vozes baixas podem parecer silêncio. O ditado e as reuniões têm prioridade. Você pode usar **Cancelar transcrição** antes de salvar. Vídeo sem áudio, silêncio e erros de leitura detectados geram um aviso. Um arquivo já cortado pode terminar sem erro quando o contêiner não informa a duração esperada.
3. Ao aparecer **Transcrição salva**, clique em **Abrir nota**. Você pode editar o texto, pesquisar na biblioteca e consultar o conteúdo no chat. Os horários indicam o início aproximado de cada trecho. Em MP4 e MOV com cortes definidos por metadados, os horários podem divergir do vídeo.

## Transcrever links em Notas

1. Em **Notas → Transcrever link…**, cole um endereço HTTPS direto de áudio ou vídeo ou o link de um vídeo público individual do YouTube. Clique em **Baixar e transcrever**. São aceitos até 500 MB e duas horas, um link por vez.
2. O RustWhisper baixa a mídia, transcreve neste computador com o Whisper e guarda o título e o texto com horários. Para links diretos, o título inicial usa o domínio do site. A mídia usa espaço temporário durante o trabalho. O endereço completo fica fora da nota.
3. Use **Cancelar download** ou **Cancelar transcrição** durante o trabalho. Vídeos sem faixa pública disponível, lives e playlists não entram na importação. Para preparar a ferramenta do YouTube em outra instalação Windows, execute `scripts/setup_youtube.ps1`.
4. O RustWhisper abre o arquivo escolhido para leitura. Guarda só a nota e usa o modelo de voz no seu dispositivo. Antes de escolher o arquivo, deixe-o disponível offline se a pasta vier de um serviço de sincronização.

## Chat com fontes

1. Em **Chat**, escolha uma sugestão ou escreva uma pergunta. Use **Enter** para consultar e **Shift+Enter** para pular uma linha. Em **Notas → Perguntar**, a consulta começa limitada à nota aberta.
2. O filtro inicial considera notas e ditados, inclusive os importados. Escolha uma pasta com suas subpastas, uma nota ou um período de criação. Os últimos 7 e 30 dias incluem hoje. No período geral, “hoje” e “ontem” também funcionam na pergunta.
3. A busca no PC procura palavras mesmo sem acentos, tarefas e trechos relevantes. Cada pergunta aceita até 2 KiB. O chat usa até cinco registros, com um trecho por registro de até 1.000 bytes. A busca pode deixar de fora sinônimos, parte de uma nota longa ou tarefas mais antigas. No filtro geral, perguntas curtas como “E quando?” podem retomar os trechos ainda disponíveis da resposta anterior. Apenas a pergunta atual e as fontes entram no pedido à IA.
4. Confira a data e o trecho embaixo da resposta. Clique no título para abrir a nota ou ler o ditado. Se a IA não tiver como responder, experimente usar uma palavra do registro ou selecionar a nota. A IA pode interpretar um trecho errado.
5. Para perguntar por voz, clique no microfone do chat. A prévia usa o Whisper local. Pare, revise e só então envie. O áudio e a pergunta ficam fora do histórico de ditados e das estatísticas. Cancelar a gravação descarta a fala. Uma pergunta enviada fica no histórico de conversas.
6. Use **Pesquisar chats**, **Arquivar**, **Restaurar** ou **Excluir**. Na janela estreita, abra **Conversas** para ver a lista. Excluir uma nota permite apagar junto as conversas que a citaram, inclusive as arquivadas. Se mantiver as conversas, as respostas ainda podem reproduzir informações da nota. Excluir um ditado também remove seu cartão de fonte e preserva as conversas e os totais.
7. Para receber respostas, configure o [destino de texto](#modo-econômico-e-ia-de-texto). Confira os trechos, a pergunta e o destino antes de confirmar. Cancelar depois do envio pode não impedir a transmissão ou a cobrança.

## Reuniões

1. No Meet, Teams ou Zoom, confira onde sai o som da chamada. Quando outro aplicativo usa o microfone por cerca de dois segundos, a bolinha pode oferecer **Abrir painel**. O aviso sozinho não grava nada. Outros programas de voz também podem acionar o aviso. É possível desligá-lo em **Reuniões → Iniciar**. **Agora não** adia os avisos por cinco minutos.
2. Também dá para abrir **Reuniões** na lateral ou com o botão direito na bolinha. Escolha título, pasta, microfone e a saída em que ouve os participantes. **Áudio do PC** pode incluir música e alertas de outros aplicativos. Prefira fones para evitar que a fala dos outros entre duas vezes. Avise os participantes e peça autorização antes de clicar em **Iniciar reunião**.
3. Veja os dois níveis e a transcrição em trechos. **Microfone** e **PC** indicam a origem do som. Você pode silenciar cada fonte, pausar tudo ou abrir **Fazer anotações**. Para voltar, clique em **Reunião** no cabeçalho. O **X** esconde o painel e mantém a captura. Use **Encerrar** na bolinha ou **Encerrar reunião** no painel para parar. Enquanto a reunião estiver ativa, o ditado e as perguntas por voz ficam bloqueados.
4. Com o canal do PC ativo, o programa pode encerrar a reunião depois que outro app libera o microfone e o som remoto para. Sem sinal confiável, também pode encerrar após um minuto de silêncio nos dois canais ativos. Confira o indicador se a chamada continuar. Se a reunião acabar e o indicador continuar ativo, encerre manualmente.
5. Acesse **Reuniões → Histórico** para ver duração, data e estado. Abra a nota e selecione **Transcrição**. Use a busca geral para pesquisar palavras faladas. O texto é salvo por trecho com o Whisper local, mesmo que você tenha escolhido a nuvem para ditados. A reunião fica fora das estatísticas de ditado. Uma interrupção preserva o que já foi salvo. Trechos em processamento ainda podem se perder.
6. Para separar vozes, o app usa uma cópia temporária local dos trechos transcritos mesmo com a gravação desligada. A cópia é removida após a tentativa de análise. Se o app for interrompido, ele tenta limpar os restos em `%LOCALAPPDATA%\RustWhisper\temporary-speech` ao abrir novamente. O tempo de processamento depende da duração da reunião. A exclusão não garante apagamento físico do disco. Se escolher **Guardar trechos de áudio neste PC**, defina de 1 a 90 dias. A opção começa em 30 dias e vale para aquela reunião. Abra **Histórico → Áudio** para ouvir ou apagar esses trechos sem excluir a nota. São trechos separados por fonte, sem os intervalos longos de silêncio. O prazo de gravações do ditado é independente.

### Calendários opcionais

Em **Reuniões → Calendários**, use o endereço secreto iCal do Google Agenda ou o link ICS de leitura do Outlook. Quem tiver esse link poderá ler sua agenda. Só use uma agenda que você possa compartilhar. O link fica no cofre do Windows e o programa consulta o provedor diretamente. **Desconectar** remove o link deste PC. Para invalidá-lo, revogue o compartilhamento no provedor.

A lista traz horários e títulos dos próximos sete dias e atualiza a cada 15 minutos. Clique em um título para usá-lo na reunião. O aviso pode chegar um minuto antes, mesmo sem microfone em uso. Eventos de dia inteiro ficam de fora e algumas repetições complexas podem não aparecer. O calendário não é necessário para usar a detecção.

## Depois da reunião

1. Ao terminar no painel, abra **Resumo**. Para voltar depois, use **Reuniões → Histórico → Ver reunião** ou **Ver reunião** na nota. Reuniões antigas continuam disponíveis com os canais originais.
2. Em **Transcrição**, espere a separação local de até oito vozes. Confira **Pessoa 1**, **Pessoa 2** e as demais antes de gerar o resumo. **Editar pessoa** permite renomear em todas as falas da pessoa, mudar só aquele trecho ou escolher um nome existente e juntar as falas. **Identificar** dá um nome a uma fala sem identificação. **Ver original** mostra a versão intacta com **Microfone** e **PC**. As correções valem só aqui.
3. Se duas vozes coincidirem, o app atribui a linha inteira à voz que ocupou mais tempo nela. Menos de um segundo de fala pode não gerar identificação. Uma voz pode aparecer com dois nomes. Caso a separação falhe, o texto fica disponível e você pode identificar as falas manualmente.
4. Escolha **Geral**, **Individual**, **Diária**, **Vendas** ou **Entrevista**. Em **+ Modelo**, salve instruções pessoais de até 2 KiB. Clique em **Resumir na nuvem**, confira a prévia, confirme o envio e marque as ações concluídas. Um novo resumo substitui o anterior e as marcações. O texto gerado fica separado da nota. Alterar nomes ou anotações pode deixar o resumo desatualizado.
5. Em **Perguntar**, faça uma pergunta completa sobre o que foi dito. Clique em um horário da resposta para ir ao trecho original. Cada pergunta usa uma seleção de até 20 trechos, com até oito referências na resposta. Anotações e resumo ajudam a escolher falas. Só as falas servem de fonte. A busca pode deixar trechos de fora. Confira as respostas antigas depois de editar nomes. Use **Limpar perguntas** para excluir todas as perguntas e respostas da reunião, inclusive as que não aparecem entre as 50 mais recentes.
6. **Resumir na nuvem** e **Perguntar na nuvem** mostram o destino e o texto antes da confirmação. O resumo envia instruções, falas com nomes e anotações. Confira se tem autorização para compartilhar esse material. Perguntas de até 2 KiB enviam apenas a pergunta e as falas selecionadas. O áudio fica aqui. O resumo aceita até 256 KiB de falas e anotações e pode exigir vários pedidos. Se interromper uma operação externa ou sair da revisão, as partes já enviadas podem ser cobradas. Uma falha mantém o resumo anterior. Confira prazos e responsáveis nas falas. Excluir a nota apaga a reunião e seus registros. Conversas do chat geral têm opção separada de exclusão.

## Backup e restauração

1. Termine o ditado ou reunião e aguarde a análise das vozes. Abra **Configurações → Privacidade e dados**. Em janelas estreitas, a aba se chama **Dados**.
2. Em **Criar backup**, escolha se quer incluir gravações. Digite e repita uma senha de 8 a 256 caracteres. Use uma frase longa e única e guarde a senha separadamente. **Se perder a senha, não será possível abrir o arquivo.**
3. Clique em **Salvar backup…** e escolha um nome novo. Aguarde a confirmação da verificação. Guarde o arquivo `.rwb` em outro dispositivo para ter uma cópia caso o PC falhe. Uma pasta sincronizada poderá enviar o arquivo ao serviço que você usa.
4. No computador de destino com o RustWhisper instalado, salve seus rascunhos. Em **Restaurar → Escolher backup…**, selecione o arquivo, digite a senha e clique em **Ver prévia**. Compare os números. Você pode cancelar aqui.
5. Para **substituir todo o histórico** do destino, marque a confirmação e clique em **Substituir dados**. O aplicativo verifica uma cópia dos dados anteriores antes de efetuar a troca. Se houver alterações desde a prévia, abra uma nova prévia. Ao terminar, use **Sair do RustWhisper** e abra de novo.

Para desfazer a troca, restaure o arquivo `Antes-de-restaurar-…rwb` em `%LOCALAPPDATA%\RustWhisper\backups` usando a mesma senha da restauração. O botão **Copiar caminho** ajuda a localizá-lo.

O arquivo inclui ditados e originais, estatísticas, pastas e notas, conversas e fontes, dicionário, reuniões, tarefas, resumos, perguntas, modelos pessoais, tema, posição da bolinha, atalho, modo de ditado e tempo de repouso. A conta de nuvem, chaves, calendários, permissões, detecção de reuniões, retenção, tons por aplicativo e escolha de motor continuam como estavam no destino. Instale os modelos de IA nesse PC se precisar.

**Atenção aos áudios.** O backup manual começa sem gravações. A cópia automática antes da troca inclui as gravações vigentes do destino. Restaurar preserva os vencimentos e ignora os áudios já vencidos. Os próprios arquivos de backup continuam com o que continham quando foram criados. Apague as cópias antigas quando não precisar mais delas.

O formato desta versão aceita até 512 MiB para textos e estrutura dos registros, 64 MiB por campo de texto e 250 mil falas por reunião. Pode haver limites menores no editor. O áudio é lido uma gravação por vez. Reserve espaço para o perfil, a cópia e a restauração.

## Onde ficam os dados

O programa guarda conversas, trechos citados, notas, o dicionário, os textos, as preferências e os totais diários em `%LOCALAPPDATA%\RustWhisper\history.sqlite3`. A base é local e não tem senha própria. Excluir um texto mantém os totais. A lista mostra 50 registros por página. Zerar estatísticas em **Configurações → Sistema** pede confirmação, apaga os totais e preserva os textos. Cada ditado dura até dez minutos. Se a gravação estiver ativa, o áudio aceito fica na mesma base, sem senha adicional. Cada minuto usa cerca de 1,92 MB. Após exclusão, o SQLite pode reutilizar o espaço sem reduzir o arquivo.

O teste sintético usa um arquivo independente em `bench\pt.wav`. O OpenWhispr não precisa ser fechado nem ter seus dados importados.

## Compilar e verificar

Na máquina preparada, basta abrir o executável. Para reconstruir em Windows x64, use Rust estável MSVC, ferramentas C++ do Visual Studio 2022, Windows SDK e um driver NVIDIA compatível. O primeiro preparo baixa o [whisper.cpp](https://github.com/ggml-org/whisper.cpp/releases/tag/b5907) e os [pesos do Whisper](https://huggingface.co/ggerganov/whisper.cpp). O script verifica os arquivos antes de usá-los.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
.\scripts\setup.ps1
.\scripts\setup-speakers.ps1
cargo build --release --locked
Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\release\rustwhisper.exe" -Destination "$env:LOCALAPPDATA\RustWhisper\RustWhisper.exe"
```

O script `setup-speakers.ps1` baixa [Sherpa ONNX 1.13.8](https://github.com/k2-fsa/sherpa-onnx/releases/tag/v1.13.8), Pyannote Segmentation 3.0 e CAM++ Advanced para `%LOCALAPPDATA%\RustWhisper\speakers`. Confere os arquivos baixados. O teste de duas vozes usa as vozes Maria e Zira do Windows.

Use **Sair** na bandeja antes de substituir o executável. O teste de voz artificial requer uma voz pt-BR do Windows e o teste da ponte usa Python 3. O conjunto completo baixa o Tiny em uma pasta temporária. Os testes da nuvem usam um servidor local e uma chave artificial em um registro temporário do cofre.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
cargo fmt --check
cargo clippy --release --all-targets -- -D warnings
python -X utf8 native/test_engine.py
.\scripts\bench.ps1
cargo test --release --locked -- --include-ignored --test-threads=1
```

Consulte [escopo](ESCOPO.md), [resultados do motor](plan/01-motor/REVIEW.md), [resultados do ditado](plan/02-ditado/REVIEW.md), [prévia ao vivo](plan/03-ao-vivo/REVIEW.md), [novo painel](plan/04-painel/REVIEW.md), [interface e busca](plan/05-interface/REVIEW.md), [estatísticas](plan/06-estatisticas/REVIEW.md), [dicionário](plan/07-dicionario/REVIEW.md), [modelos e gravações](plan/08-modelos/REVIEW.md), [notas](plan/09-notas/REVIEW.md) e [estado do projeto](plan/STATUS.md).
