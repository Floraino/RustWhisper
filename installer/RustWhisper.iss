; Compile com scripts/build_installer.ps1, que prepara a pasta Stage.
#ifndef AppVersion
  #error Use scripts/build_installer.ps1
#endif
#ifndef AppName
  #define AppName "RustWhisper"
  #define Id "{{6E0C2B1D-3C0B-4B57-9C35-2F3B4A7D1E20}"
#endif
#define Nemotron "nemotron-3.5-asr-streaming-0.6b-Q5_K_M.gguf"
#define NemotronHash "86429e8c4f7fdcf9b3312269ad1ca6669478ba7805331c4aea7a2e33e9910d65"
#define Whisper "ggml-large-v3-turbo-q5_0.bin"
#define WhisperHash "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2"
#define YoutubeHash "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6"

[Setup]
AppId={#Id}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=RustWhisper
VersionInfoVersion={#AppVersion}
; O aplicativo procura motores e dados nesta pasta, por isso ela não é uma escolha.
DefaultDirName={localappdata}\RustWhisper
DisableDirPage=yes
DirExistsWarning=no
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
LicenseFile={#Stage}\LICENSE.txt
SetupIconFile={#Stage}\RustWhisper.ico
UninstallDisplayIcon={app}\RustWhisper.ico
OutputBaseFilename=RustWhisper-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchiveExtraction=full
CloseApplications=no

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Types]
Name: "padrao"; Description: "Ditado, reuniões e links"
Name: "personalizado"; Description: "Escolher componentes"; Flags: iscustom

[Components]
; O Inno não soma arquivos com Check, então o espaço dos downloads vai aqui.
Name: "app"; Description: "RustWhisper com ditado Nemotron (baixa 560 MB)"; Types: padrao personalizado; Flags: fixed; ExtraDiskSpaceRequired: 559647200
Name: "links"; Description: "Links do YouTube em Notas (baixa 24 MB)"; Types: padrao; ExtraDiskSpaceRequired: 23676803
Name: "whisper"; Description: "Whisper para reuniões, arquivos e links (NVIDIA, baixa 1,3 GB)"; Types: padrao; ExtraDiskSpaceRequired: 1903655531; Check: HasNvidia

[Tasks]
Name: "desktop"; Description: "Criar atalho na Área de Trabalho"; Flags: unchecked

[Files]
Source: "{#Stage}\RustWhisper.exe"; DestDir: "{app}"; Components: app; Flags: ignoreversion
Source: "{#Stage}\RustWhisper.ico"; DestDir: "{app}"; Components: app; Flags: ignoreversion
Source: "{#Stage}\LICENSE.txt"; DestDir: "{app}"; Components: app; Flags: ignoreversion
Source: "{#Stage}\licencas\*"; DestDir: "{app}\licencas"; Components: app; Flags: ignoreversion recursesubdirs
Source: "{#Stage}\crt\*"; DestDir: "{app}"; Components: app; Flags: ignoreversion
Source: "{#Stage}\crt\*"; DestDir: "{app}\transcribe-0.6.0"; Components: app; Flags: ignoreversion
Source: "{#Stage}\crt\*"; DestDir: "{app}\speakers"; Components: app; Flags: ignoreversion
Source: "{#Stage}\transcribe-0.6.0\*"; DestDir: "{app}\transcribe-0.6.0"; Components: app; Flags: ignoreversion recursesubdirs
Source: "{#Stage}\speakers\*"; DestDir: "{app}\speakers"; Components: app; Flags: ignoreversion
Source: "https://huggingface.co/handy-computer/nemotron-3.5-asr-streaming-0.6b-gguf/resolve/6d44e540bc31b0de1dbe174a3cea87f53a7f22fb/{#Nemotron}"; DestDir: "{app}\models"; DestName: "{#Nemotron}"; ExternalSize: 559647200; Hash: "{#NemotronHash}"; Components: app; Flags: external download ignoreversion; Check: Missing('models\{#Nemotron}', '{#NemotronHash}')
Source: "https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe"; DestDir: "{app}\youtube-tools"; DestName: "yt-dlp.exe"; ExternalSize: 23676803; Hash: "{#YoutubeHash}"; Components: links; Flags: external download ignoreversion; Check: Missing('youtube-tools\yt-dlp.exe', '{#YoutubeHash}')
Source: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/{#Whisper}"; DestDir: "{app}\models"; DestName: "{#Whisper}"; ExternalSize: 574041195; Hash: "{#WhisperHash}"; Components: whisper; Flags: external download ignoreversion; Check: Missing('models\{#Whisper}', '{#WhisperHash}')
Source: "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-win-cuda-12.4.0-x64.zip"; DestDir: "{app}\b5907"; DestName: "whisper.zip"; ExternalSize: 1329614336; Hash: "34f872ce724ca1ff0a4afca481853e5ee74250f8cb22153e499f953562846039"; Excludes: "*.exe"; Components: whisper; Flags: external download extractarchive recursesubdirs ignoreversion; Check: WhisperEngineMissing
Source: "{#Stage}\rw-engine-v4.exe"; DestDir: "{app}\b5907\Release"; Components: whisper; Flags: ignoreversion
Source: "{#Stage}\crt\*"; DestDir: "{app}\b5907\Release"; Components: whisper; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\RustWhisper.exe"; IconFilename: "{app}\RustWhisper.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\RustWhisper.exe"; IconFilename: "{app}\RustWhisper.ico"; Tasks: desktop

[Run]
Filename: "{app}\RustWhisper.exe"; Description: "Abrir o RustWhisper"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Os modelos podem ter sido baixados pelo próprio aplicativo. Histórico, notas e backups ficam.
Type: files; Name: "{app}\models\*.bin"
Type: files; Name: "{app}\models\*.gguf"
Type: dirifempty; Name: "{app}\models"
Type: filesandordirs; Name: "{app}\b5907\Release"
Type: files; Name: "{app}\youtube-tools\yt-dlp.exe"
Type: dirifempty; Name: "{app}\youtube-tools"

[Code]
function OpenEvent(Access: Cardinal; Inherit: BOOL; Name: String): THandle;
  external 'OpenEventW@kernel32.dll stdcall';
function CloseHandle(Handle: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';

var
  Checked: TStringList;

function HasNvidia: Boolean;
begin
  Result := FileExists(ExpandConstant('{sys}\nvcuda.dll'));
end;

{ O instalador consulta várias vezes. O resultado fica guardado para não reler arquivos grandes. }
function Missing(Name, Hash: String): Boolean;
var
  Path: String;
begin
  if Checked = nil then
    Checked := TStringList.Create;
  Result := Checked.IndexOf('falta ' + Name) >= 0;
  if Result or (Checked.IndexOf('pronto ' + Name) >= 0) then
    exit;
  Path := ExpandConstant('{app}\') + Name;
  Result := True;
  try
    if FileExists(Path) then
      Result := CompareText(GetSHA256OfFile(Path), Hash) <> 0;
  except
    Log('Arquivo ilegível, será baixado: ' + Name);
  end;
  if Result then
    Checked.Add('falta ' + Name)
  else
    Checked.Add('pronto ' + Name);
end;

function Sized(Name: String; Expected: Int64): Boolean;
var
  Size: Int64;
begin
  Result := FileSize64(ExpandConstant('{app}\b5907\Release\') + Name, Size) and (Size = Expected);
end;

function WhisperEngineMissing: Boolean;
begin
  Result := not (Sized('ggml-cuda.dll', 681573376) and Sized('cublasLt64_12.dll', 473551360)
    and Sized('cublas64_12.dll', 100033536) and Sized('cudart64_12.dll', 553984)
    and Sized('ggml-base.dll', 698880) and Sized('ggml.dll', 60416) and Sized('whisper.dll', 1313792));
end;

{ O aplicativo mantém este evento enquanto está aberto, inclusive na bandeja. }
function IsOpen: Boolean;
var
  Handle: THandle;
begin
  Handle := OpenEvent($100000, False, 'Local\{#AppName}.Open');
  Result := Handle <> 0;
  if Result then
    CloseHandle(Handle);
end;

function WaitForExit: Boolean;
begin
  Result := True;
  while Result and IsOpen do
    Result := SuppressibleMsgBox('O RustWhisper está aberto. Clique com o botão direito no ícone da bandeja, escolha Sair e tente de novo.',
      mbError, MB_RETRYCANCEL, IDCANCEL) = IDRETRY;
end;

function InitializeSetup: Boolean;
begin
  Result := WaitForExit;
end;

{ O download pode demorar e o aplicativo pode ter sido aberto nesse meio-tempo. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if not WaitForExit then
    Result := 'Feche o RustWhisper pela bandeja e tente de novo.';
end;

function InitializeUninstall: Boolean;
begin
  Result := WaitForExit;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Command: String;
begin
  { Remove o início com o Windows só se ele apontar para esta instalação. }
  if (Step = usPostUninstall)
    and RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'RustWhisper', Command)
    and (Pos(Lowercase('"' + ExpandConstant('{app}\RustWhisper.exe') + '"'), Lowercase(Command)) = 1) then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'RustWhisper');
end;
