# 0020 — Instalador do Windows e licença

Data: 2026-12-21. Aprovado por Pedro.

- O RustWhisper usa a licença MIT.
- O instalador do Windows é feito com Inno Setup, por usuário e sem pedir administrador.
- O pacote leva o aplicativo, o motor Nemotron, a separação de vozes e as bibliotecas do Visual C++ que eles exigem. Os modelos e o yt-dlp são baixados da origem oficial na instalação, com SHA-256 conferido.
- O Whisper é opcional e só aparece com placa NVIDIA, porque o motor atual não funciona sem ela.
- O aplicativo fica em `%LOCALAPPDATA%\RustWhisper`, onde já procura os motores e os dados. Desinstalar preserva o histórico.

O executável não tem assinatura digital, que exige um certificado pago ou aprovação em um programa para código aberto. O Windows pode mostrar o aviso do SmartScreen.
