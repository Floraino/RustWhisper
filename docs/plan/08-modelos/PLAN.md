# 08 — Execução

1. Preparar dependências, versão e decisões. Conferir compilação e compatibilidade.
2. Em cópias separadas, testar antes de implementar cada interface independente. Integrar uma por vez e rodar a suíte após cada integração.
   - src/models.rs e src/engine.rs — catálogo, download, seleção e tempo ocioso. Verificar falha, cancelamento, integridade e proteção do ativo.
   - src/recordings.rs — WAV em memória e reprodutor. Testar ida e volta e rejeição de conteúdo inválido.
   - src/cloud.rs — cofre do Windows e transcrição HTTPS. Validar montagem, respostas, falhas e ausência de vazamentos com dados artificiais.
3. src/history.rs e src/history/ — gravação vinculada ao texto e substituição. Testar exclusão, validade, base antiga e totais.
4. src/settings.rs e src/controller* — preferências e fluxo local por padrão. Testar migração, cancelamento, autorização e falhas.
5. src/ui* — seleção e download, tempo, privacidade e chaves. Histórico com reprodução e comparação. Conferir capturas isoladas em duas dimensões e temas.
6. Revisão independente, ajustes em cancelamento e repouso (src/desktop.rs, src/controller.rs e src/ui*), testes completos em release, fala artificial e execução isolada. Preservar versão anterior, instalar e registrar no README, REVIEW e STATUS.
