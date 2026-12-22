# AGENTS.md — RustWhisper

Contrato de trabalho para qualquer agente de IA neste repositório. `CLAUDE.md` aponta para cá.
O jeito de trabalhar (grilling, spec-loop, equipe, git, testes) vem do
padrão global `PADRAO.md` do mantenedor, fora deste repositório. Aqui fica só o que é deste projeto.
Se algo aqui conflitar com o padrão, vale este arquivo.

## O produto

Ditado pessoal em português que insere texto no aplicativo em uso. Histórico, estatísticas, notas, reuniões e chat conforme docs/ESCOPO.md. Windows 11 primeiro, macOS depois.

## Stack (ADR 0001)

| Camada | Escolha | Observação |
|---|---|---|
| Aplicativo e interface | Rust, egui/eframe | Compilado para desktop |
| Fala | whisper.cpp, Large V3 Turbo Q5 e transcribe.cpp, Nemotron Streaming 3.5 Q5 no ditado do Windows | ADR 0017. Whisper serve arquivos e reuniões e segue disponível no ditado |
| Persistência | SQLite | Somente no perfil local |

### Integrações externas

| Função | Provedor | Credencial |
|---|---|---|
| Baixar modelo e motor | Hugging Face e GitHub | Nenhuma |
| IA local | Whisper e Nemotron no Windows, apenas voz | Nenhuma |
| Transcrição externa opcional | Groq e OpenAI, apenas áudio final | Cofre do Windows ou Chaves do Mac |
| IA de texto opcional (correção com tom, notas, reuniões e chat) | Groq, OpenAI e OpenRouter conforme ADRs 0015 e 0019 | Cofre do Windows ou Chaves do Mac |

## Referência de produto

Antes de cada fase, conferir o comportamento no GitHub do OpenWhispr em relação à referência do ADR 0003 e ao escopo aprovado. [Comparação inicial](docs/research/11-reunioes-e-paridade.md). Reuniões usam captura confirmada e agenda opcional conforme o ADR 0011. Aplicar TDD também na detecção, retenção, agenda e isolamento do áudio de reunião.

## Regras de arquitetura (não negociáveis)

- Separar as partes de Windows e macOS da lógica de ditado. Manter interface em pt-BR, com teclado, acessibilidade e temas claro e escuro.
- Áudio e texto ficam locais por padrão. A nuvem para o áudio final exige ativação explícita após aviso. A prévia de voz e a comparação são locais. Somente a correção de ditados pode enviar texto automaticamente após autorização específica. Chat, notas e reuniões exigem confirmação individual conforme ADR 0015. Nunca transmitir o áudio da pergunta. Nunca usar a nuvem para recuperar uma falha local nem mudar de gratuito para pago automaticamente.
- Não registrar fala, texto ditado ou segredos em logs. Dados, modelos e binários ficam fora da árvore sincronizada do OneDrive.
- A importação explícita cria uma cópia em memória do OpenWhispr fechado, sem alterar o original. Só salvar após a confirmação da prévia. Nunca acessar a base real em testes.

## Estrutura de pastas

```
src/          Aplicativo Rust
native/       Integração mínima com a biblioteca de transcrição
scripts/      Preparação e medições reproduzíveis
docs/         Escopo, decisões, fases e validações
```

## Comandos

```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\RustWhisper\target"
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

No Mac, seguir [MACOS.md](MACOS.md). A checagem cruzada de tipos Rust não valida o SDK da Apple, o pacote assinado, o foco nem as permissões físicas.

## Testes onde TDD é obrigatório

Transcrição, ciclo de gravação, perda de foco, descarte de áudio, histórico, notas, importação, busca de fontes, autorização do chat e isolamento da pergunta por voz, contagem, dicionário, atalhos de voz, correção, inserção multilinha, exclusão, credenciais, permissões e qualquer custo externo. Usar dados sintéticos. Não ligar o microfone em testes automatizados.

## Fora de escopo (não implemente sem pedir)

Contas, colaboração, cobrança, versão móvel, captura global de texto digitado e uso de dados pessoais para desenvolvimento. Publicar versões no GitHub só a pedido do mantenedor.
