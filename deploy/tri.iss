#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef App
  #define App "..\release\windows\tri"
#endif
#ifndef Out
  #define Out "..\release"
#endif
#define Guid "B2E1A7D4-93C6-4F0B-8E57-1D6A0C7F42E9"

[Setup]
AppId={{{#Guid}}
AppName=tri
AppVersion={#Version}
AppVerName=tri {#Version}
AppPublisher=valb-mig
AppPublisherURL=https://github.com/valb-mig/tri
AppSupportURL=https://github.com/valb-mig/tri/issues
DefaultDirName={localappdata}\Programs\tri
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ShowLanguageDialog=no
CloseApplications=no
RestartApplications=no
ChangesEnvironment=yes
WizardStyle=modern hidebevels
SetupIconFile=..\assets\logo\tri.ico
UninstallDisplayIcon={app}\tri.exe
UninstallDisplayName=tri
OutputDir={#Out}
OutputBaseFilename=tri-setup
Compression=lzma2/max
SolidCompression=yes

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Files]
Source: "setup\claro\*"; DestDir: "{tmp}\claro"; Flags: dontcopy
Source: "setup\escuro\*"; DestDir: "{tmp}\escuro"; Flags: dontcopy
Source: "{#App}\tri.exe"; DestDir: "{app}"; Flags: ignoreversion; BeforeInstall: Say('Copiando o tri')
Source: "{#App}\bin\tri.exe"; DestDir: "{app}\bin"; Flags: ignoreversion; BeforeInstall: Aside
Source: "setup\*"; DestDir: "{app}\setup"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\tri"; Filename: "{app}\tri.exe"; BeforeInstall: Say('Criando atalhos')
Name: "{userdesktop}\tri"; Filename: "{app}\tri.exe"

[UninstallDelete]
Type: files; Name: "{app}\bin\tri.old"
Type: files; Name: "{localappdata}\tri\frame.json"
Type: dirifempty; Name: "{localappdata}\tri"

[Code]
const
  W = 540;
  H = 360;
  Mark = 56;
  Frames = 31;
  Spins = 12;
  Click = $00F5;
  CloseWindow = $0010;
  Patience = 24;
  GitPage = 'https://git-scm.com/download/win';
  Entry = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{' + '{#Guid}' + '}_is1';
  Env = 'Environment';

var
  Art: String;
  Ink, Sub, Paper, Box, Line: TColor;
  Logo: TBitmapImage;
  LogoFrame, Turn: Integer;
  Timer: NativeUInt;
  Title, Note, Stop: TNewStaticText;
  Bar, Fill: TPanel;
  Boxes: array[0..2] of TPanel;
  Rows: array[0..2] of TNewStaticText;
  Ticks, Spinner: array[0..2] of TBitmapImage;
  Steps: TStringList;
  Open, Fetch, Done: TBitmapButton;
  Dialog: TSetupForm;
  Finished, Removing, Installing, Agreed: Boolean;

function SetTimer(Wnd: HWND; Id: NativeUInt; Elapse: LongWord; Func: NativeInt): NativeUInt; external 'SetTimer@user32.dll stdcall';
function KillTimer(Wnd: HWND; Id: NativeUInt): Integer; external 'KillTimer@user32.dll stdcall';
function FindWindow(Kind, Name: String): HWND; external 'FindWindowW@user32.dll stdcall';
function DwmSetWindowAttribute(Wnd: HWND; Attr: LongWord; var Value: Integer; Size: LongWord): Integer; external 'DwmSetWindowAttribute@dwmapi.dll stdcall delayload';

function Quiet: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/VERYSILENT') = 0 then
      Result := True;
end;

procedure Dress;
begin
  if IsWinDark then begin
    Ink := $EBEDED;
    Sub := $919696;
    Paper := $181818;
    Box := $262626;
    Line := $303030;
  end else begin
    Ink := $2B2014;
    Sub := $716659;
    Paper := $FFFFFF;
    Box := $F3F1EF;
    Line := $E3DED9;
  end;
end;

function Tone: String;
begin
  if IsWinDark then
    Result := 'escuro\'
  else
    Result := 'claro\';
end;

procedure Corner(F: TForm);
var
  V: Integer;
begin
  try
    V := 2;
    DwmSetWindowAttribute(F.Handle, 33, V, 4);
    V := Line;
    DwmSetWindowAttribute(F.Handle, 34, V, 4);
  except
  end;
end;

procedure Shape(F: TForm);
begin
  F.BorderStyle := bsNone;
  F.Color := Paper;
  F.ClientWidth := ScaleX(W);
  F.ClientHeight := ScaleY(H);
end;

function Text(P: TWinControl; X, Y, Width, Size: Integer; Bold: Boolean; Color: TColor; Align: TAlignment; S: String): TNewStaticText;
begin
  Result := TNewStaticText.Create(P);
  Result.Parent := P;
  Result.AutoSize := False;
  Result.WordWrap := True;
  Result.Alignment := Align;
  Result.Color := Paper;
  if Bold then
    Result.Font.Name := 'Segoe UI Semibold'
  else
    Result.Font.Name := 'Segoe UI';
  Result.Font.Size := Size;
  Result.Font.Color := Color;
  Result.SetBounds(ScaleX(X), ScaleY(Y), ScaleX(Width), ScaleY(40));
  Result.Caption := S;
  Result.AdjustHeight;
end;

function Clip(P: TWinControl; X, Y, Width, Height: Integer): TPanel;
begin
  Result := TPanel.Create(P);
  Result.Parent := P;
  Result.BevelOuter := bvNone;
  Result.ParentBackground := False;
  Result.Color := Paper;
  Result.Caption := '';
  Result.SetBounds(ScaleX(X), ScaleY(Y), ScaleX(Width), ScaleY(Height));
end;

function Picture(P: TWinControl; Name: String; X, Y, Width, Height: Integer): TBitmapImage;
begin
  Result := TBitmapImage.Create(P);
  Result.Parent := P;
  Result.BackColor := Paper;
  Result.Stretch := True;
  Result.PngImage.LoadFromFile(Art + Name);
  Result.SetBounds(ScaleX(X), ScaleY(Y), ScaleX(Width), ScaleY(Height));
end;

function Button(P: TWinControl; Name: String; X, Y, Width, Height: Integer; Back: TColor): TBitmapButton;
begin
  Result := TBitmapButton.Create(P);
  Result.Parent := P;
  Result.BackColor := Back;
  Result.Stretch := True;
  Result.Cursor := crHand;
  Result.PngImage.LoadFromFile(Art + Name);
  Result.SetBounds(ScaleX(X) - 2, ScaleY(Y) - 2, ScaleX(Width) + 4, ScaleY(Height) + 4);
end;

procedure Frame(F: TForm; Dim: Boolean);
var
  Hole: TPanel;
begin
  Shape(F);
  Hole := Clip(F, 242, 40, Mark, Mark);
  if Dim then begin
    Logo := Picture(Hole, 'apagada.png', 0, 0, Mark, Mark);
    LogoFrame := Frames - 1;
  end else begin
    Logo := Picture(Hole, 'escrita.png', 0, 0, Mark * Frames, Mark);
    LogoFrame := 0;
  end;
  Title := Text(F, 0, 109, W, 13, True, Ink, taCenter, '');
  Note := Text(F, 80, 135, 380, 10, False, Sub, taCenter, '');
  Text(F, 28, 326, 200, 9, False, Sub, taLeftJustify, 'tri {#Version}');
end;

procedure SetBar(Pos, Max: Integer);
begin
  if (Bar <> nil) and (Max > 0) then
    Fill.Width := Int64(Bar.Width) * Pos div Max;
end;

procedure Render;
var
  I, N, First, K: Integer;
  Live: Boolean;
begin
  N := Steps.Count;
  First := N - 3;
  if First < 0 then
    First := 0;
  for I := 0 to 2 do begin
    K := First + I;
    Rows[I].Visible := K < N;
    Boxes[I].Visible := K < N;
    if K < N then begin
      Live := (K = N - 1) and not Finished;
      Rows[I].Caption := Steps[K];
      if Live then
        Rows[I].Font.Color := Ink
      else
        Rows[I].Font.Color := Sub;
      Ticks[I].Visible := not Live;
      Spinner[I].Visible := Live;
    end;
  end;
end;

procedure Say(S: String);
begin
  if Steps = nil then
    exit;
  if (Steps.Count > 0) and (Steps[Steps.Count - 1] = S) then
    exit;
  Steps.Add(S);
  Render;
end;

procedure Aside;
var
  Old, Gone: String;
begin
  Old := ExpandConstant('{app}\bin\tri.exe');
  Gone := ExpandConstant('{app}\bin\tri.old');
  DeleteFile(Gone);
  RenameFile(Old, Gone);
  Say('Preparando o comando do terminal');
end;

procedure Tick(Wnd: HWND; Msg: LongWord; Id: NativeUInt; Time: LongWord);
var
  I: Integer;
begin
  if (Logo <> nil) and (LogoFrame < Frames - 1) then begin
    LogoFrame := LogoFrame + 1;
    Logo.Left := -ScaleX(Mark) * LogoFrame;
  end;
  Turn := (Turn + 1) mod (Spins * 2);
  for I := 0 to 2 do
    if Spinner[I] <> nil then
      Spinner[I].Left := -ScaleX(14) * (Turn div 2);
  if Installing and not Finished then
    SetBar(WizardForm.ProgressGauge.Position, WizardForm.ProgressGauge.Max);
  if Removing and (UninstallProgressForm <> nil) then
    SetBar(UninstallProgressForm.ProgressBar.Position, UninstallProgressForm.ProgressBar.Max);
end;

procedure Progress(F: TForm);
var
  I: Integer;
begin
  Bar := Clip(F, 120, 149, 300, 3);
  Picture(Bar, 'trilho.png', 0, 0, 300, 3);
  Fill := Clip(Bar, 0, 0, 0, 3);
  Picture(Fill, 'carga.png', 0, 0, 300, 3);
  for I := 0 to 2 do begin
    Boxes[I] := Clip(F, 120, 170 + I * 24, 14, 14);
    Ticks[I] := Picture(Boxes[I], 'visto.png', 0, 0, 14, 14);
    Spinner[I] := Picture(Boxes[I], 'giro.png', 0, 0, 14 * Spins, 14);
    Rows[I] := Text(F, 142, 168 + I * 24, 278, 10, False, Sub, taLeftJustify, '');
  end;
  Steps := TStringList.Create;
  Render;
end;

procedure Start;
begin
  Timer := SetTimer(0, 0, 40, CreateCallback(@Tick));
end;

procedure Halt;
begin
  if Timer <> 0 then
    KillTimer(0, Timer);
  Timer := 0;
end;

procedure Press(B: TButton);
begin
  PostMessage(B.Handle, Click, 0, 0);
end;

procedure StopClick(Sender: TObject);
begin
  Press(WizardForm.CancelButton);
end;

procedure DoneClick(Sender: TObject);
begin
  Press(WizardForm.NextButton);
end;

procedure OpenClick(Sender: TObject);
var
  Rc: Integer;
begin
  ExecAsOriginalUser(ExpandConstant('{app}\tri.exe'), '', '', SW_SHOWNORMAL, ewNoWait, Rc);
  DoneClick(Sender);
end;

procedure FetchClick(Sender: TObject);
var
  Rc: Integer;
begin
  ShellExecAsOriginalUser('open', GitPage, '', '', SW_SHOWNORMAL, ewNoWait, Rc);
  DoneClick(Sender);
end;

procedure YesClick(Sender: TObject);
begin
  Agreed := True;
  Dialog.Close;
end;

procedure NoClick(Sender: TObject);
begin
  Agreed := False;
  Dialog.Close;
end;

function Sheet(Dim: Boolean; Head, Body: String): TSetupForm;
begin
  Result := CreateCustomForm(W, H, True, True);
  Dialog := Result;
  Frame(Result, Dim);
  if not Dim then begin
    LogoFrame := Frames - 1;
    Logo.Left := -ScaleX(Mark) * LogoFrame;
  end;
  Title.Caption := Head;
  Note.Caption := Body;
  Note.AdjustHeight;
end;

function Ask(F: TSetupForm): Boolean;
begin
  F.Position := poScreenCenter;
  Corner(F);
  Agreed := False;
  F.ShowModal;
  Result := Agreed;
  Logo := nil;
  F.Free;
end;

function Held(Exe: String): Boolean;
var
  F: TFileStream;
begin
  Result := False;
  if not FileExists(Exe) then
    exit;
  try
    F := TFileStream.Create(Exe, fmOpenReadWrite or fmShareExclusive);
    F.Free;
  except
    Result := True;
  end;
end;

function Closed(Folder: String): Boolean;
var
  I: Integer;
  Wnd: HWND;
begin
  for I := 1 to Patience do begin
    Result := not Held(Folder + 'tri.exe') and not Held(Folder + 'bin\tri.exe');
    if Result then
      exit;
    Wnd := FindWindow('Zed::Window', 'tri');
    if Wnd <> 0 then
      PostMessage(Wnd, CloseWindow, 0, 0);
    Sleep(250);
  end;
end;

function Leave(Folder: String): Boolean;
var
  F: TSetupForm;
begin
  Result := Closed(Folder);
  while not Result and not Quiet do begin
    F := Sheet(False, 'O tri está apagando uma worktree', 'Fechar agora deixaria a pasta pela metade. Espere terminar e tente de novo.');
    Button(F, 'tentar.png', 152, 192, 128, 36, Paper).OnClick := @YesClick;
    Button(F, 'depois.png', 288, 192, 100, 36, Paper).OnClick := @NoClick;
    if not Ask(F) then
      exit;
    Result := Closed(Folder);
  end;
end;

function Git: Boolean;
var
  Rc: Integer;
begin
  Result := Exec(ExpandConstant('{cmd}'), '/c where git', '', SW_HIDE, ewWaitUntilTerminated, Rc) and (Rc = 0);
end;

procedure Hide;
begin
  WizardForm.NextButton.Top := ScaleY(H) + 100;
  WizardForm.BackButton.Top := ScaleY(H) + 100;
  WizardForm.CancelButton.Top := ScaleY(H) + 100;
end;

function InitializeSetup: Boolean;
begin
  Dress;
  Art := ExpandConstant('{tmp}\') + Tone;
  ForceDirectories(Art);
  ExtractTemporaryFiles('{tmp}\' + Tone + '*');
  Result := Leave(ExpandConstant('{localappdata}\Programs\tri\'));
end;

procedure InitializeWizard;
begin
  Frame(WizardForm, False);
  WizardForm.OuterNotebook.Visible := False;
  Hide;
  Title.Caption := 'Instalando o tri';
  Progress(WizardForm);
  Stop := Text(WizardForm, 412, 326, 100, 9, False, Sub, taRightJustify, 'Cancelar');
  Stop.Cursor := crHand;
  Stop.OnClick := @StopClick;
  Open := Button(WizardForm, 'abrir.png', 180, 192, 94, 36, Paper);
  Open.OnClick := @OpenClick;
  Open.Visible := False;
  Fetch := Button(WizardForm, 'baixar.png', 168, 192, 106, 36, Paper);
  Fetch.OnClick := @FetchClick;
  Fetch.Visible := False;
  Done := Button(WizardForm, 'fechar.png', 282, 192, 78, 36, Paper);
  Done.OnClick := @DoneClick;
  Done.Visible := False;
  Say('Preparando a instalação');
  Installing := True;
  Start;
end;

procedure Finish;
var
  I: Integer;
begin
  Finished := True;
  Bar.Visible := False;
  Stop.Visible := False;
  for I := 0 to 2 do begin
    Rows[I].Visible := False;
    Boxes[I].Visible := False;
  end;
  if Git then begin
    Title.Caption := 'Pronto';
    Note.Caption := 'O tri ficou no menu Iniciar e na área de trabalho. O comando tri funciona num terminal novo.';
    Open.Visible := True;
  end else begin
    Title.Caption := 'Pronto, mas falta o Git';
    Note.Caption := 'O tri usa o Git para ler os seus repos. Instale o Git para Windows e abra o tri de novo.';
    Fetch.Visible := True;
  end;
  Note.AdjustHeight;
  Done.Visible := True;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  Hide;
  Corner(WizardForm);
  if CurPageID = wpReady then
    Press(WizardForm.NextButton);
  if CurPageID = wpFinished then
    Finish;
end;

procedure Reach(Add: Boolean);
var
  Bin, Path: String;
begin
  Bin := ExpandConstant('{app}\bin');
  if not RegQueryStringValue(HKCU, Env, 'Path', Path) then
    Path := '';
  if Pos(';' + Lowercase(Bin) + ';', ';' + Lowercase(Path) + ';') > 0 then begin
    if Add then
      exit;
    Path := ';' + Path + ';';
    StringChangeEx(Path, ';' + Bin + ';', ';', True);
    Path := Copy(Path, 2, Length(Path) - 2);
  end else begin
    if not Add then
      exit;
    if (Path <> '') and (Path[Length(Path)] <> ';') then
      Path := Path + ';';
    Path := Path + Bin;
  end;
  RegWriteExpandStringValue(HKCU, Env, 'Path', Path);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then begin
    Reach(True);
    RegWriteStringValue(HKCU, Entry, 'UninstallString', '"' + ExpandConstant('{uninstallexe}') + '" /SILENT');
  end;
end;

procedure DeinitializeSetup;
begin
  Halt;
end;

function Confirm: Boolean;
var
  F: TSetupForm;
begin
  F := Sheet(True, 'Desinstalar o tri?', 'Saem do computador o app, os atalhos e o comando tri. Seus repos e worktrees não são tocados.');
  Button(F, 'desinstalar.png', 167, 192, 108, 36, Paper).OnClick := @YesClick;
  Button(F, 'cancelar.png', 283, 192, 90, 36, Paper).OnClick := @NoClick;
  Result := Ask(F);
end;

function InitializeUninstall: Boolean;
var
  From: String;
  Found: TFindRec;
begin
  Dress;
  if not Quiet then begin
    From := ExpandConstant('{app}\setup\') + Tone;
    Art := AddBackslash(GetTempDir) + 'tri-setup\';
    ForceDirectories(Art);
    if FindFirst(From + '*.png', Found) then
    try
      repeat
        CopyFile(From + Found.Name, Art + Found.Name, False);
      until not FindNext(Found);
    finally
      FindClose(Found);
    end;
  end;
  Result := (Quiet or Confirm) and Leave(ExpandConstant('{app}\'));
end;

procedure InitializeUninstallProgressForm;
begin
  if Quiet then
    exit;
  Frame(UninstallProgressForm, True);
  UninstallProgressForm.OuterNotebook.Visible := False;
  UninstallProgressForm.CancelButton.Top := ScaleY(H) + 100;
  Title.Caption := 'Desinstalando o tri';
  Progress(UninstallProgressForm);
  Say('Fechando o tri');
  Removing := True;
  Corner(UninstallProgressForm);
  Start;
end;

procedure Farewell;
var
  F: TSetupForm;
begin
  F := Sheet(True, 'O tri foi removido', 'Seus repos e worktrees continuam como estavam.');
  Button(F, 'fechar.png', 231, 174, 78, 36, Paper).OnClick := @YesClick;
  Ask(F);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then begin
    Say('Removendo o app e os atalhos');
    Reach(False);
  end;
  if CurUninstallStep = usPostUninstall then begin
    Removing := False;
    Halt;
    if not Quiet then
      Farewell;
  end;
end;

procedure DeinitializeUninstall;
begin
  Halt;
  if Art <> '' then
    DelTree(Art, True, True, True);
end;
