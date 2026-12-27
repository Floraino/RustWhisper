; Compile com scripts/build_installer.ps1, que prepara a pasta Stage.
#ifndef AppVersion
  #error Use scripts/build_installer.ps1
#endif
#ifndef AppName
  #define AppName "RustWhisper"
  #define Id "{{6E0C2B1D-3C0B-4B57-9C35-2F3B4A7D1E20}"
  #define Home "{localappdata}\RustWhisper"
#else
  ; O ensaio nunca usa a pasta do aplicativo instalado.
  #define Home "{localappdata}\" + AppName + "\RustWhisper"
#endif
#define Nemotron "nemotron-3.5-asr-streaming-0.6b-Q5_K_M.gguf"
#define NemotronHash "86429e8c4f7fdcf9b3312269ad1ca6669478ba7805331c4aea7a2e33e9910d65"
#define Whisper "ggml-large-v3-turbo-q5_0.bin"
#define WhisperHash "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2"
#define EngineHash "34f872ce724ca1ff0a4afca481853e5ee74250f8cb22153e499f953562846039"
#define NemotronUrl "https://huggingface.co/handy-computer/nemotron-3.5-asr-streaming-0.6b-gguf/resolve/6d44e540bc31b0de1dbe174a3cea87f53a7f22fb/" + Nemotron
#define WhisperUrl "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/" + Whisper
#define EngineUrl "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-win-cuda-12.4.0-x64.zip"
#define YoutubeUrl "https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe"
#define YoutubeHash "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6"

[Setup]
AppId={#Id}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=RustWhisper
VersionInfoVersion={#AppVersion}
; O aplicativo procura motores e dados nesta pasta, por isso ela não é uma escolha.
DefaultDirName={#Home}
DisableDirPage=yes
UsePreviousAppDir=no
DirExistsWarning=no
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
LicenseFile={#Stage}\LICENSE.txt
SetupIconFile={#Stage}\RustWhisper.ico
UninstallDisplayIcon={app}\RustWhisper.ico
OutputBaseFilename={#AppName}-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchiveExtraction=full
CloseApplications=no
; Acumular manteria as regras antigas, que apagavam qualquer modelo da pasta.
UninstallLogMode=overwrite

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Types]
Name: "padrao"; Description: "Ditado, reuniões e links"
Name: "personalizado"; Description: "Escolher componentes"; Flags: iscustom

[Components]
; O Inno não conhece os downloads feitos em [Code], então o espaço vai aqui.
; O do Whisper soma o pacote, o que sai dele e o modelo, que convivem durante a instalação.
Name: "app"; Description: "RustWhisper com ditado Nemotron (baixa 560 MB)"; Types: padrao personalizado; Flags: fixed; ExtraDiskSpaceRequired: 559647200
Name: "links"; Description: "Links do YouTube em Notas (baixa 24 MB)"; Types: padrao; ExtraDiskSpaceRequired: 23676803
Name: "whisper"; Description: "Whisper para reuniões, arquivos e links (NVIDIA, baixa 1,3 GB)"; Types: padrao; ExtraDiskSpaceRequired: 3226956395; Check: HasNvidia

[Tasks]
Name: "desktop"; Description: "Criar atalho na Área de Trabalho"; Flags: unchecked

[Files]
; Vem antes do aplicativo: até aqui, cancelar deixa a versão anterior inteira.
Source: "{tmp}\whisper.zip"; DestDir: "{app}\b5907"; Excludes: "*.exe"; Components: whisper; Flags: external extractarchive recursesubdirs ignoreversion; Check: Downloaded('whisper.zip')
Source: "{#Stage}\RustWhisper.exe"; DestDir: "{app}"; Components: app; Flags: ignoreversion; BeforeInstall: LockCancel
Source: "{#Stage}\RustWhisper.ico"; DestDir: "{app}"; Components: app; Flags: ignoreversion
Source: "{#Stage}\LICENSE.txt"; DestDir: "{app}"; Components: app; Flags: ignoreversion
Source: "{#Stage}\licencas\*"; DestDir: "{app}\licencas"; Components: app; Flags: ignoreversion recursesubdirs
Source: "{#Stage}\crt\*"; DestDir: "{app}"; Components: app; Flags: ignoreversion
Source: "{#Stage}\crt\*"; DestDir: "{app}\transcribe-0.6.0"; Components: app; Flags: ignoreversion
Source: "{#Stage}\crt\*"; DestDir: "{app}\speakers"; Components: app; Flags: ignoreversion
Source: "{#Stage}\transcribe-0.6.0\*"; DestDir: "{app}\transcribe-0.6.0"; Components: app; Flags: ignoreversion recursesubdirs
Source: "{#Stage}\speakers\*"; DestDir: "{app}\speakers"; Components: app; Flags: ignoreversion
Source: "{#Stage}\rw-engine-v4.exe"; DestDir: "{app}\b5907\Release"; Components: whisper; Flags: ignoreversion
Source: "{#Stage}\crt\*"; DestDir: "{app}\b5907\Release"; Components: whisper; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\RustWhisper.exe"; IconFilename: "{app}\RustWhisper.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\RustWhisper.exe"; IconFilename: "{app}\RustWhisper.ico"; Tasks: desktop

[Run]
Filename: "{app}\RustWhisper.exe"; Description: "Abrir o RustWhisper"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Só arquivos do aplicativo, pelo nome. Histórico, notas, backups e arquivos alheios ficam.
Type: files; Name: "{app}\models\{#Nemotron}"
Type: files; Name: "{app}\models\ggml-tiny.bin"
Type: files; Name: "{app}\models\ggml-base.bin"
Type: files; Name: "{app}\models\ggml-small.bin"
Type: files; Name: "{app}\models\ggml-medium.bin"
Type: files; Name: "{app}\models\ggml-large-v3.bin"
Type: files; Name: "{app}\models\ggml-large-v3-q5_0.bin"
Type: files; Name: "{app}\models\ggml-large-v3-turbo.bin"
Type: files; Name: "{app}\models\ggml-large-v3-turbo-q5_0.bin"
Type: dirifempty; Name: "{app}\models"
Type: files; Name: "{app}\b5907\Release\SDL2.dll"
Type: files; Name: "{app}\b5907\Release\cublas64_12.dll"
Type: files; Name: "{app}\b5907\Release\cublasLt64_12.dll"
Type: files; Name: "{app}\b5907\Release\cudart64_12.dll"
Type: files; Name: "{app}\b5907\Release\ggml-base.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-alderlake.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-cannonlake.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-cascadelake.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-haswell.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-icelake.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-sandybridge.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-skylakex.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-sse42.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cpu-x64.dll"
Type: files; Name: "{app}\b5907\Release\ggml-cuda.dll"
Type: files; Name: "{app}\b5907\Release\ggml.dll"
Type: files; Name: "{app}\b5907\Release\llama.dll"
Type: files; Name: "{app}\b5907\Release\nvblas64_12.dll"
Type: files; Name: "{app}\b5907\Release\nvrtc-builtins64_124.dll"
Type: files; Name: "{app}\b5907\Release\nvrtc64_120_0.dll"
Type: files; Name: "{app}\b5907\Release\parakeet.dll"
Type: files; Name: "{app}\b5907\Release\whisper.dll"
Type: files; Name: "{app}\b5907\Release\msvcp140.dll"
Type: files; Name: "{app}\b5907\Release\msvcp140_1.dll"
Type: files; Name: "{app}\b5907\Release\vcruntime140.dll"
Type: files; Name: "{app}\b5907\Release\vcruntime140_1.dll"
Type: files; Name: "{app}\b5907\Release\vcomp140.dll"
Type: files; Name: "{app}\b5907\Release\rw-engine-v4.exe"
Type: dirifempty; Name: "{app}\b5907\Release"
Type: dirifempty; Name: "{app}\b5907"
Type: files; Name: "{app}\youtube-tools\yt-dlp.exe"
Type: dirifempty; Name: "{app}\youtube-tools"

[Code]
function CreateEvent(Security: Cardinal; Manual, Initial: BOOL; Name: String): THandle;
  external 'CreateEventW@kernel32.dll stdcall';
function CloseHandle(Handle: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';

var
  Checked: TStringList;
  Page: TDownloadWizardPage;
  Lock: THandle;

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

function WhisperEngineMissing: Boolean;
begin
  Result := Missing('b5907\Release\ggml.dll', '2f78d9b76139cec82e8b6e039e5e79167bd3f51382fd69032969b8b0d701fffe')
    or Missing('b5907\Release\cudart64_12.dll', 'd28e42265da7462162a54da6b7a99ea4fa2caf8139d862bb500db875d0b32dfc')
    or Missing('b5907\Release\ggml-base.dll', 'b54a7ed111effca72ed1b9b06b826a246441539f05c54077c2358d32201ac25c')
    or Missing('b5907\Release\ggml-cpu-sse42.dll', '0b31b5eb1eec69626fae17f6688c25082b109f678cea8cf8136060f365cfbbeb')
    or Missing('b5907\Release\ggml-cpu-x64.dll', '62e8f400b01dcaba5a4ec263dff7d225a290d2b6c487fbb8f180c8788bd409b8')
    or Missing('b5907\Release\ggml-cpu-alderlake.dll', 'fcbab62541129821c4012312f82928e6545d61444d6edd674bc75384a02a2432')
    or Missing('b5907\Release\ggml-cpu-haswell.dll', '8204e9a317921f307ae72bf66a7b1551fb67c9bcfa3e771f7fbfcffe97c6859c')
    or Missing('b5907\Release\ggml-cpu-sandybridge.dll', '28541d727eb91403d19c42b42e3ccbe13816e825fd0d4ab6aa7c7c21e82c8738')
    or Missing('b5907\Release\ggml-cpu-cannonlake.dll', 'bc806ac33b512a6042ef1b94d85d28d7592e32d37212463016bad44bb598904c')
    or Missing('b5907\Release\ggml-cpu-skylakex.dll', 'fe17afbfc70eba22bc362ff84c85606ab7ebdc5bc8b6479ccc3ec223cad04602')
    or Missing('b5907\Release\ggml-cpu-cascadelake.dll', '1a8f127ff05c52d8b988fd48fff40cb1059428e3860a490590110cacc5e18228')
    or Missing('b5907\Release\ggml-cpu-icelake.dll', '6e8d70c7c7d87af8fb81be798e41f37e84193e3a3cc72bd37cf40b268479d651')
    or Missing('b5907\Release\whisper.dll', 'c7d9775804955884e1a12bb2cdefb92d66150e5ddd15fee9d665737cc380c842')
    or Missing('b5907\Release\cublas64_12.dll', 'e40202fe4223c1cd2d2dce7beec59e1ed61c7801bd827309183be9b50e358f4c')
    or Missing('b5907\Release\cublasLt64_12.dll', '2a896460bef60ed57ef32b0875812f355a6984e671d638bb632f5e8c1d7a831f')
    or Missing('b5907\Release\ggml-cuda.dll', '8d3577a656c3cee098d59f607feb979f88b92512a7c07d58c928db40a92fcdff');
end;

function Downloaded(Name: String): Boolean;
begin
  Result := FileExists(ExpandConstant('{tmp}\') + Name);
end;

procedure LockCancel;
begin
  WizardForm.CancelButton.Enabled := False;
end;

procedure Unlock;
begin
  if Lock <> 0 then
    CloseHandle(Lock);
  Lock := 0;
end;

{ O aplicativo cria este evento ao abrir e desiste se ele já existir. Segurar o evento
  impede que ele abra enquanto os arquivos mudam. }
function WaitForExit: Boolean;
begin
  Result := True;
  while Result and (Lock = 0) do
  begin
    Lock := CreateEvent(0, False, False, 'Local\{#AppName}.Open');
    if Lock = 0 then
      RaiseException('Não consegui verificar se o RustWhisper está aberto.');
    if DLLGetLastError = 183 then
    begin
      Unlock;
      Result := SuppressibleMsgBox('O RustWhisper está aberto. Clique com o botão direito no ícone da bandeja, escolha Sair e tente de novo.',
        mbError, MB_RETRYCANCEL, IDCANCEL) = IDRETRY;
    end;
  end;
end;

function InitializeSetup: Boolean;
begin
  Result := WaitForExit;
  Unlock;
end;

procedure InitializeWizard;
begin
  Page := CreateDownloadPage(SetupMessage(msgWizardPreparing), SetupMessage(msgPreparingDesc), nil);
end;

procedure Place(Name, Folder: String);
var
  Source, Target: String;
begin
  if not Downloaded(Name) then
    exit;
  Source := ExpandConstant('{tmp}\') + Name;
  Target := ExpandConstant('{app}\') + Folder + '\' + Name;
  ForceDirectories(ExtractFileDir(Target));
  if FileExists(Target) and not DeleteFile(Target) then
    RaiseException('Não consegui substituir ' + Target);
  { Renomear não funciona se a pasta temporária estiver em outro disco. }
  if not RenameFile(Source, Target) and not FileCopy(Source, Target, False) then
  begin
    DeleteFile(Target);
    RaiseException('Não consegui gravar ' + Target);
  end;
end;

{ Tudo é baixado e conferido antes de tocar no que está instalado. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{#Home}')) <> 0 then
  begin
    Result := 'O RustWhisper só funciona em ' + ExpandConstant('{#Home}') + '.';
    exit;
  end;
  if Checked <> nil then
    Checked.Clear;
  Page.Clear;
  if Missing('models\{#Nemotron}', '{#NemotronHash}') then
    Page.Add('{#NemotronUrl}', '{#Nemotron}', '{#NemotronHash}');
  if WizardIsComponentSelected('links') and Missing('youtube-tools\yt-dlp.exe', '{#YoutubeHash}') then
    Page.Add('{#YoutubeUrl}', 'yt-dlp.exe', '{#YoutubeHash}');
  if WizardIsComponentSelected('whisper') then
  begin
    if Missing('models\{#Whisper}', '{#WhisperHash}') then
      Page.Add('{#WhisperUrl}', '{#Whisper}', '{#WhisperHash}');
    if WhisperEngineMissing then
      Page.Add('{#EngineUrl}', 'whisper.zip', '{#EngineHash}');
  end;
  Page.Show;
  try
    try
      Page.Download;
      if WaitForExit then
      begin
        Place('{#Nemotron}', 'models');
        Place('{#Whisper}', 'models');
        Place('yt-dlp.exe', 'youtube-tools');
      end
      else
        Result := 'Feche o RustWhisper pela bandeja e tente de novo.';
    except
      Result := 'Nada mudou no aplicativo. ' + GetExceptionMessage;
    end;
  finally
    Page.Hide;
  end;
  if Result <> '' then
    Unlock;
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step = ssPostInstall then
    Unlock;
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
