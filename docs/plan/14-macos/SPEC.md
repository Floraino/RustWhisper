# 14 — RustWhisper no Mac

Pedro confirmou os cinco pontos em 21/12/2026. Usar o mesmo aplicativo nos dois computadores, com os dados sob controle do usuário. Ver [ADR 0014](../../decisions/0014-macos.md).

1. Mac com Apple Silicon e macOS 14.2 ou posterior. Reaproveitar painel, temas, animações, bolinha, notas, histórico, estatísticas, chat e controles de privacidade. Menu de estado para reabrir e sair. Manter a versão do Windows.
2. Ditado em português com prévia e texto final locais pelo Whisper Large V3 Turbo Q5 acelerado por Metal. Atalho Globo/Fn configurável, alternar ou segurar. Com destino incerto, mudança de foco ou permissão negada, impedir colagem indevida e permitir recuperar o texto.
3. Detectar uso do microfone por outros aplicativos sem gravar em repouso. Oferecer reunião. Capturar microfone e som dos aplicativos separadamente só após confirmação. Distinguir falha de permissão de silêncio. Manter transcrição e ações da reunião.
4. Restaurar .rwb nos dois sentidos com prévia, confirmação, cópia anterior e adaptação de atalho. Chaves, permissões, agendas e ativação de serviços continuam locais. Validar com perfis sintéticos.
5. Preparar .app para uso pessoal e roteiro de instalação e teste. Verificar regressões no Windows. Só declarar aprovado no Mac depois de compilar e testar no equipamento, incluindo permissões, foco, reunião e restauração nos dois sentidos.

Fora de escopo ficam Intel, App Store, distribuição pública, sincronização automática, alterações silenciosas das preferências do sistema e gravação automática de chamadas.
