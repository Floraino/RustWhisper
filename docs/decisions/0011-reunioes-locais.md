# 0011 — Detectar uma chamada e gravá-la são ações separadas

Em 21/12/2026 Pedro aprovou a detecção de reuniões do OpenWhispr. Usar sinais locais do Windows, sem analisar o áudio antes da autorização. Detectar apenas oferece iniciar. A confirmação deve informar que áudio de outras pessoas, música e alertas de outros programas podem entrar na transcrição. Sem bot, publicação no chat da chamada ou captura automática. Não salvar um histórico de avisos descartados.

A reunião não herda provedor, retenção, colagem ou contagem dos ditados. O texto confirmado usa o campo de transcrição da nota. As regras do ADR 0010 continuam aplicáveis a consultas explícitas no chat. Para limitar a exposição da agenda, aceitar assinatura iCalendar de leitura de Google e Microsoft sem servidor de intermediação. Tratar a URL da agenda como segredo. Não publicar calendário automaticamente.
