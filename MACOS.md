# RustWhisper 0.15.0 no Mac

O pacote inclui o código e o instalador. O próprio Mac cria e assina o aplicativo para uso pessoal. A compilação no Mac ainda precisa de confirmação. No Mac, a transcrição usa o Whisper.

## Instalar

Use um Mac com chip M1 ou posterior, macOS 14.2 ou mais recente e o Terminal nativo. Você precisa das ferramentas da Apple com SDK 14.2 ou superior, Python 3, [Rust estável](https://rustup.rs/) e [CMake](https://cmake.org/download/). Se faltarem as ferramentas da Apple, execute `xcode-select --install`. A instalação baixa bibliotecas e modelos de vários gigabytes. Guarde a pasta fora de locais sincronizados.

1. Descompacte o arquivo na pasta Downloads do Mac. Se já usa outra versão do RustWhisper nesse Mac, encerre pelo menu.
2. Abra o Terminal e execute os comandos abaixo. O primeiro entra na pasta. O segundo prepara o app com o Whisper em português, separação de vozes e chat local. Para instalar só o ditado e as funções que dispensam o Qwen e a identificação de vozes, retire `--completo`.

```sh
cd ~/Downloads/RustWhisper-0.15.0
python3 scripts/setup_macos.py --completo
```

3. Depois da mensagem de instalação concluída, execute `open ~/Applications/RustWhisper.app`. Se algum teste ou download falhar, guarde a mensagem de erro. A versão anterior só é retirada depois das verificações e fica guardada em uma pasta `anterior-…` junto aos dados.

Para transcrever links públicos do YouTube em **Notas**, execute também `python3 scripts/setup_youtube_macos.py` da pasta do pacote. Links diretos HTTPS usam o próprio aplicativo.

O app usa `~/Library/Application Support/RustWhisper` para dados e modelos. Os arquivos de compilação ficam em `~/Library/Caches/RustWhisper`. As chaves de provedores e as agendas usam as Chaves do Mac, separadas do backup. A instalação não envia suas gravações ou notas.

## Primeiro teste

1. Libere **Acessibilidade** em Ajustes do Sistema → Privacidade e Segurança para o atalho e a inserção. Se necessário, encerre e reabra o app. Se a tecla Globo abrir emojis ou trocar o idioma, escolha **Não fazer nada** para essa tecla nos ajustes de Teclado. O app não muda essa preferência sozinho.
2. Abra um documento vazio no Editor de Texto. Toque em **Globo/Fn**, autorize o microfone e diga “A reunião começa às nove”. Confira a onda e a prévia. Toque novamente. O texto deve aparecer uma vez. A primeira carga do modelo pode demorar. Se um editor não aceitar a inserção, use **Copiar** no histórico. Teste **Enviar** apenas no documento vazio, pois ele também pressiona Enter.
3. Mude de janela durante o ditado. Confira que nada foi colado em outra janela. Em Configurações → Atalhos, teste **Segurar** e uma combinação alternativa. No modo **Alternar**, Fn com seta deve ser ignorado. Em **Segurar**, a combinação deve cancelar sem colar.
4. Arraste a bolinha para os quatro cantos. O X do painel deve manter o controle visível. Reabra pelo menu na barra superior. Confira os temas, a animação e a opção de iniciar com o sistema. Autorize em Itens de Início se o Mac pedir.
5. Abra uma chamada de teste autorizada. O uso externo do microfone é uma pista, inclusive se for outro tipo de app. O convite pode aparecer sem gravar. Abra **Reuniões** pelo menu se não houver convite. Só clique em **Iniciar** com consentimento dos participantes. O som da saída pode incluir outros apps. Libere o áudio do sistema quando solicitado e, se necessário, reabra e tente de novo. Observe os dois medidores, teste silenciar cada fonte, finalize e confira a nota. Em saídas com vários fluxos, só o primeiro é usado.
6. Teste um resumo e uma pergunta sobre uma nota fictícia. Encerre pelo menu e confira que o Ollama privado foi encerrado. Um encerramento forçado do sistema pode impedir a limpeza.
7. Reabra e vá a **Notas → Transcrever arquivo**. Escolha um áudio curto e arraste um vídeo de teste. Confira se a nota tem título e horários. Teste também cancelar antes de salvar. [Guia de mídia](README.md#transcrever-arquivos-em-notas).

## Transferir os dados

Use primeiro perfis de teste com dados fictícios. Em **Configurações → Privacidade e dados**, crie um arquivo `.rwb` com senha e leve-o ao outro computador. Confira a prévia e teste cancelar. **Confirmar substitui os dados do destino.** A restauração cria uma cópia anterior protegida com a mesma senha. Reabra o aplicativo para carregar as preferências. Repita no sentido contrário e compare o histórico, as notas, as estatísticas e os áudios válidos que escolheu incluir.

Ctrl direito corresponde ao Globo/Fn. F21 a F24 voltam ao Globo/Fn no Mac. As outras combinações compatíveis são preservadas, com Alt equivalente a Option. Conexões, chaves e permissões precisam ser configuradas em cada computador.
