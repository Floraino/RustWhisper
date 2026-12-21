# RustWhisper

A prévia 0.4.0 para Windows 11 reúne as fases 01 a 07. O reconhecimento é local e em português. Use a bolinha ou o atalho para iniciar. A fala ambiente sozinha não liga o microfone.

## Primeiro teste

1. Abra `%LOCALAPPDATA%\RustWhisper\RustWhisper.exe`. O **X** do painel deixa a bolinha ativa. Um clique direito na bolinha reabre o painel. Para encerrar, clique com o botão direito no ícone da bandeja e escolha **Sair**.
2. Abra uma linha em branco no Bloco de Notas. Use **Ctrl + Alt + F9**, solte as teclas e diga “A reunião começa amanhã às nove horas”. As ondas indicam o nível do microfone. A primeira prévia pode demorar um pouco mais, pois o modelo precisa carregar.
3. Use o mesmo atalho para parar. Confira se o texto aparece uma vez, sem Enter. A prévia mostra trechos recentes, pode mudar e cede lugar ao resultado do áudio completo ao finalizar.
4. Com o cursor no Bloco de Notas, clique na bolinha para ditar. Passe o ponteiro sobre o símbolo da onda à esquerda. O quadrado **Parar e revisar** interrompe o microfone. Role sobre a revisão para ler um texto longo. Use **Colar** para inserir só o texto ou **Enviar ↵** para inserir e pressionar Enter. Em conversas, Enter pode disparar a mensagem. Em terminais, pode executar um comando. Faça o primeiro teste só no Bloco de Notas.
5. Experimente o **X** da bolinha para descartar e confirme que os totais não mudaram. A seta para baixo recolhe o controle sem parar a gravação. Clique no disco para expandir. Os dois quadrados sobrepostos copiam o ditado. O visto na revisão salva no histórico.
6. Teste mudar de janela enquanto fala. Ao detectar a mudança, o aplicativo bloqueia a inserção. Use **Copiar** para recuperar o texto. O botão do painel inicia sem destino externo. Com o painel em foco, Esc cancela o ditado.
7. Em **Configurações → Atalhos**, use **Alterar atalho**, pressione a combinação e teste **Alternar** ou **Segurar**. Neste último modo, solte para colar. Em **Preferências**, escolha um canto ou arraste a bolinha. Confira se o modo, a posição, a tecla e o tema persistem ao sair e abrir novamente.
8. Em **Início**, use **Ctrl+K** para pesquisar no histórico inteiro. Se a tecla de ditado já for Ctrl+K, a busca usa **Ctrl+F**. Experimente digitar uma palavra sem os acentos. Esc fecha a busca.
9. Em **Estatísticas**, selecione Hoje, Semana, Mês ou Tudo. A semana começa na segunda-feira. O calendário de seis meses e a sequência são independentes do filtro. Use as setas no calendário para consultar cada dia. O tempo economizado é uma estimativa comparada a digitar 40 palavras por minuto.
10. Se quiser iniciar junto com o Windows, ative **Configurações → Sistema → Iniciar com o Windows**. Por padrão, essa opção fica desligada. Nessa modalidade, o painel começa oculto e o microfone desligado. Abrir novamente o executável mostra o painel. Encerre versões anteriores pela bandeja para evitar conflito de atalhos.

A aparência e as animações seguem o [código do OpenWhispr 1.12.7](https://github.com/OpenWhispr/openwhispr/tree/34ff0ff1f924b51e448237483fc3c46e6e3b1b23), adaptado para Rust. Veja os [créditos do OpenWhispr](assets/OpenWhispr-LICENSE.txt) e da [Noto Sans](assets/Noto-LICENSE.txt).

O modo **Ctrl direito** também pode disparar ao copiar ou colar com essa tecla. Um toque muito curto pode passar despercebido. Prefira o atalho padrão se usa esse Ctrl em combinações. O Windows pode recusar teclas reservadas ou ocupadas.

Alguns editores, campos web da mesma janela, jogos e aplicativos com privilégios de administrador podem não aceitar a inserção ou compartilhar o mesmo controle de foco. Verifique o campo antes de enviar. Ao abrir o painel durante a revisão, o foco muda para o RustWhisper.

## Dicionário e atalhos de voz

1. Em **Dicionário**, adicione nomes separados por vírgulas ou cole uma lista com uma palavra por linha. Em **Criar correção**, escreva como a expressão costuma sair e como deve ficar. Experimente trocar “rust whisper” por “RustWhisper”.
2. Em **Snippets**, clique em **Criar snippet**. Em **Quando eu disser**, use “minha assinatura”. Em **Inserir este texto**, escreva duas linhas, com “Até logo” e “Equipe • {{data}} às {{hora}}”. Salve, dite a frase e confira a revisão. O app usa a data e a hora locais no fim da gravação. As duas palavras faladas contam uma vez nas estatísticas.
3. Uma frase só pode ter uma regra. A expressão mais longa tem prioridade. O aplicativo ignora diferenças de maiúsculas, preserva acentos e aplica as regras uma única vez. A prévia ainda pode mudar. As dicas ao Whisper usam até 100 termos recentes, com limite de 550 unidades UTF-16. Frases com vírgulas entram apenas nas regras finais. A sugestão de grafia depende do reconhecimento.
4. O app insere várias linhas diretamente nos campos compatíveis do Windows (Edit e RichEdit). Outros campos, incluindo muitos navegadores, podem exigir **Copiar** na revisão e colagem manual. As regras não leem a área de transferência. Só a ação **Enviar** pede Enter.
5. Em **Configurações → Preferências**, ative **Correção com IA local** se quiser revisar pontuação e repetições com o Qwen3 4B. A opção começa desligada. O carregamento ocorre em segundo plano e pode demorar na primeira vez. Se a revisão demorar mais de três segundos, falhar, mudar palavras protegidas ou exceder 1.500 caracteres de entrada, o ditado segue com as regras locais. Confira a pontuação antes de enviar mensagens importantes.
6. Se a frase mudar, **Ver original** permite ler e copiar o que o Whisper reconheceu. A busca considera as duas versões. Excluir apaga as duas juntas. Apagar uma regra não muda ditados anteriores.

## Onde ficam os dados

O programa guarda o dicionário, os textos, as preferências e os totais diários em `%LOCALAPPDATA%\RustWhisper\history.sqlite3`. A base é local e não tem senha própria. Excluir um texto mantém os totais. A lista mostra 50 registros por página. Zerar estatísticas em **Configurações → Sistema** pede confirmação, apaga os totais e preserva os textos. A prévia descarta o áudio após o ditado e limita cada gravação a dez minutos. O motor permanece pronto por cinco minutos de inatividade.

Não há envio à nuvem, cadastro ou cobrança. O teste sintético usa um arquivo independente em `bench\pt.wav`. O OpenWhispr não precisa ser fechado nem ter seus dados importados.

## Compilar e verificar

Na máquina preparada, basta abrir o executável. Para reconstruir em Windows x64, use Rust estável MSVC, ferramentas C++ do Visual Studio 2022, Windows SDK e um driver NVIDIA compatível. O primeiro preparo baixa o [whisper.cpp](https://github.com/ggml-org/whisper.cpp/releases/tag/b5907) e os [pesos do Whisper](https://huggingface.co/ggerganov/whisper.cpp). O script verifica os arquivos antes de usá-los.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
.\scripts\setup.ps1
cargo build --release --locked
Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\release\rustwhisper.exe" -Destination "$env:LOCALAPPDATA\RustWhisper\RustWhisper.exe"
```

Para instalar a revisão opcional pelo PowerShell 7, rode `.\scripts\setup-correction.ps1` com internet. O script verifica o pacote portátil do [Ollama 0.40.25](https://github.com/ollama/ollama/releases/tag/v0.40.25) e a versão de [Qwen3 4B](https://ollama.com/library/qwen3:4b) em `%LOCALAPPDATA%\RustWhisper`. Nenhum serviço de inicialização é criado. O teste `local_corrector` requer essa instalação.

Use **Sair** na bandeja antes de substituir o executável. O teste de voz artificial requer uma voz pt-BR do Windows e o teste da ponte usa Python 3.

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
cargo fmt --check
cargo clippy --release --all-targets -- -D warnings
python -X utf8 native/test_engine.py
.\scripts\bench.ps1
cargo test --release -- --include-ignored
```

Consulte [escopo](docs/ESCOPO.md), [resultados do motor](docs/plan/01-motor/REVIEW.md), [resultados do ditado](docs/plan/02-ditado/REVIEW.md), [prévia ao vivo](docs/plan/03-ao-vivo/REVIEW.md), [novo painel](docs/plan/04-painel/REVIEW.md), [interface e busca](docs/plan/05-interface/REVIEW.md), [estatísticas](docs/plan/06-estatisticas/REVIEW.md), [dicionário](docs/plan/07-dicionario/REVIEW.md) e [estado do projeto](docs/plan/STATUS.md).
