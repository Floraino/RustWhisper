# 17 — Nemotron no ditado ao vivo

Pedro confirmou usar o Nemotron Streaming 3.5 0.6B Q5_K_M como novo padrão de ditado no Windows com o motor instalado. Usar o mesmo arquivo do [ensaio em português brasileiro](../../research/16-nemotron-vs-turbo.md).

1. Em **Configurações → Voz**, alternar entre Nemotron e o modelo Whisper já escolhido, inicialmente Large V3 Turbo Q5 para instalações padrão. Mostrar o motor em uso. Persistir a escolha no dispositivo. Se a instalação ainda não tiver o motor novo, o Whisper fica disponível para uso e a configuração explica a disponibilidade.
2. Usar o atalho e a bolinha existentes. Com Nemotron, mandar novas amostras de 16 kHz ao modelo em sequência, mostrar a prévia no fluxo de gravação e finalizar o mesmo fluxo ao parar. Não colar prévias. Um cancelamento ou mudança de foco segue as regras existentes de descarte e autorização de colagem. Se a prévia falhar, tentar o áudio completo uma vez com o próprio Nemotron e avisar em caso de falha final.
3. O modelo de ditado não muda o Whisper de arquivos e reuniões. O Nemotron usa só processamento de áudio local. Carregar um motor de fala por vez e aplicar o tempo de repouso configurado. Manter retenção, dicionário e regras existentes de correção após o ditado.
4. Em **Transcrever novamente**, permitir comparar o áudio já guardado em ambos os motores, sem habilitar retenção nem trocar preferências. Preservar o original até uma ação explícita de substituição.
5. Validar no Windows com voz sintética e o motor real, incluindo prévia, final, cancelamento, alternância e comparação. Preparar a opção nativa Windows. A execução física com microfone fica no checkpoint de Pedro.

Sem trocar o motor dos arquivos e reuniões, integrar serviços externos ao Nemotron ou exigir Python na aplicação.
