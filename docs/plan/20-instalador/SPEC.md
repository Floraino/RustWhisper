# 20 — Instalador do Windows

Uma pessoa sem ferramentas de programação instala o RustWhisper com um arquivo e consegue ditar. [Decisão](../../decisions/0020-instalador-e-licenca.md).

## Critérios de aceite

1. Um arquivo `RustWhisper-Setup-x.y.z.exe`, em português, instala sem administrador, Rust, Visual Studio ou Python.
2. Após instalar, o Nemotron transcreve usando só arquivos do instalador e dos downloads conferidos.
3. Downloads usam HTTPS e SHA-256. Arquivo diferente do esperado não é instalado.
4. Whisper só é oferecido com placa NVIDIA. Links do YouTube são opcionais.
5. Atualizar preserva histórico, notas, chaves e preferências e não baixa de novo modelos íntegros.
6. Com o aplicativo aberto, pedir para sair pela bandeja antes de instalar ou desinstalar.
7. Desinstalar remove programa, motores, modelos, atalhos e início com o Windows. Preserva histórico, notas, gravações e backups.
8. O pacote inclui a licença MIT e as licenças de terceiros.

## Fora de escopo

Assinatura digital, atualização automática, instalador do Mac, Whisper sem placa NVIDIA e publicação do projeto.
