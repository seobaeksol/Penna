; Penna Inno Setup 7.1.1 Windows Installer Script
; Build after running: .\scripts\cargo-msvc.cmd dist

#ifndef MyAppVersion
  #define MyAppVersion "1.1.0"
#endif
#define MyAppName "Penna"
#define MyAppPublisher "Penna Contributors"
#define MyAppURL "https://github.com/seobaeksol/Penna"
#define MyAppExeName "penna.exe"
#define MyAppAssocKey "Penna.Markdown"
#define DistDir "..\..\target\dist\penna-" + MyAppVersion + "-windows-x64"

[Setup]
AppId={{8F6E2A7C-9D3E-4C47-9D5E-1A4F0C8B1001}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern dynamic windows11 hidebevels
WizardBackColor=#FFFFFF
WizardBackColorDynamicDark=#0D1117
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=yes
CloseApplicationsFilter=*.exe
RestartApplications=yes
UninstallDisplayName={#MyAppName}
UninstallDisplayIcon={app}\{#MyAppExeName}
SetupIconFile=..\..\assets\icons\penna.ico
LicenseFile=..\..\LICENSE-MIT
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppName} Native Markdown Viewer & Editor Installer
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}
ChangesAssociations=yes
ChangesEnvironment=yes
ShowLanguageDialog=auto
OutputDir=..\..\target\dist
OutputBaseFilename=Penna-{#MyAppVersion}-Setup-x64
Compression=lzma2/ultra64
SolidCompression=yes
TimeStampsInUTC=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "chinesesimplified"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"

[CustomMessages]
english.TaskGroupIcons=Additional icons:
english.TaskDesktopIcon=Create a &Desktop shortcut
english.TaskGroupIntegration=Windows integration:
english.TaskAssocMd=Associate .md and .markdown files with Penna
english.TaskAddToPath=Add Penna to PATH (enable "penna" CLI command)
english.LaunchProgram=Launch %1

korean.TaskGroupIcons=추가 아이콘:
korean.TaskDesktopIcon=바탕 화면에 바로 가기 만들기(&D)
korean.TaskGroupIntegration=Windows 통합:
korean.TaskAssocMd=.md 및 .markdown 파일을 Penna로 열도록 연결(&A)
korean.TaskAddToPath=PATH 환경 변수에 Penna 추가 (터미널에서 "penna" 실행)
korean.LaunchProgram=%1 실행

japanese.TaskGroupIcons=追加アイコン:
japanese.TaskDesktopIcon=デスクトップにショートカットを作成する(&D)
japanese.TaskGroupIntegration=Windows 統合:
japanese.TaskAssocMd=.md および .markdown ファイルを Penna に関連付ける(&A)
japanese.TaskAddToPath=PATH 環境変数に Penna を追加 (端末で "penna" を実行可能にする)
japanese.LaunchProgram=%1 を起動する

chinesesimplified.TaskGroupIcons=附加图标:
chinesesimplified.TaskDesktopIcon=创建桌面快捷方式(&D)
chinesesimplified.TaskGroupIntegration=Windows 系统集成:
chinesesimplified.TaskAssocMd=将 .md 和 .markdown 文件关联到 Penna(&A)
chinesesimplified.TaskAddToPath=将 Penna 添加到 PATH 环境变量 (支持命令行运行 "penna")
chinesesimplified.LaunchProgram=启动 %1

[Tasks]
Name: "desktopicon"; Description: "{cm:TaskDesktopIcon}"; GroupDescription: "{cm:TaskGroupIcons}"; Flags: unchecked
Name: "assocmd"; Description: "{cm:TaskAssocMd}"; GroupDescription: "{cm:TaskGroupIntegration}"
Name: "addtopath"; Description: "{cm:TaskAddToPath}"; GroupDescription: "{cm:TaskGroupIntegration}"

[Files]
Source: "{#DistDir}\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#DistDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#DistDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#DistDir}\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#DistDir}\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\.md"; ValueType: string; ValueName: ""; ValueData: "{#MyAppAssocKey}"; Flags: uninsdeletevalue; Tasks: assocmd
Root: HKA; Subkey: "Software\Classes\.markdown"; ValueType: string; ValueName: ""; ValueData: "{#MyAppAssocKey}"; Flags: uninsdeletevalue; Tasks: assocmd
Root: HKA; Subkey: "Software\Classes\{#MyAppAssocKey}"; ValueType: string; ValueName: ""; ValueData: "Penna Markdown Document"; Flags: uninsdeletekey; Tasks: assocmd
Root: HKA; Subkey: "Software\Classes\{#MyAppAssocKey}\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName},0"; Tasks: assocmd
Root: HKA; Subkey: "Software\Classes\{#MyAppAssocKey}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: assocmd
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".md"; ValueData: ""; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".markdown"; ValueData: ""; Flags: uninsdeletekey

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
function GetPathRegRoot: Integer;
begin
  if IsAdminInstallMode then
    Result := HKEY_LOCAL_MACHINE
  else
    Result := HKEY_CURRENT_USER;
end;

function GetPathRegSubkey: string;
begin
  if IsAdminInstallMode then
    Result := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
  else
    Result := 'Environment';
end;

function NormalizePathEntry(const Value: string): string;
begin
  Result := Trim(Value);
  if Length(Result) > 1 then
    Result := RemoveBackslashUnlessRoot(Result);
end;

procedure AddToPath(const Dir: string);
var
  RootKey: Integer;
  Subkey: string;
  CurrentPath: string;
  TargetDir: string;
  Remaining: string;
  Segment: string;
  SepPos: Integer;
  NewPath: string;
begin
  RootKey := GetPathRegRoot;
  Subkey := GetPathRegSubkey;
  TargetDir := NormalizePathEntry(Dir);
  if TargetDir = '' then
    Exit;

  if not RegQueryStringValue(RootKey, Subkey, 'Path', CurrentPath) then
    CurrentPath := '';

  Remaining := CurrentPath;
  while Remaining <> '' do
  begin
    SepPos := Pos(';', Remaining);
    if SepPos > 0 then
    begin
      Segment := Copy(Remaining, 1, SepPos - 1);
      Delete(Remaining, 1, SepPos);
    end
    else
    begin
      Segment := Remaining;
      Remaining := '';
    end;

    if CompareText(NormalizePathEntry(Segment), TargetDir) = 0 then
      Exit;
  end;

  if CurrentPath = '' then
    NewPath := TargetDir
  else if CurrentPath[Length(CurrentPath)] = ';' then
    NewPath := CurrentPath + TargetDir
  else
    NewPath := CurrentPath + ';' + TargetDir;

  RegWriteExpandStringValue(RootKey, Subkey, 'Path', NewPath);
end;

procedure RemoveFromPath(const Dir: string);
var
  RootKey: Integer;
  Subkey: string;
  CurrentPath: string;
  TargetDir: string;
  Remaining: string;
  Segment: string;
  TrimmedSegment: string;
  SepPos: Integer;
  UpdatedPath: string;
  Changed: Boolean;
begin
  RootKey := GetPathRegRoot;
  Subkey := GetPathRegSubkey;
  TargetDir := NormalizePathEntry(Dir);
  if TargetDir = '' then
    Exit;

  if not RegQueryStringValue(RootKey, Subkey, 'Path', CurrentPath) then
    Exit;

  UpdatedPath := '';
  Changed := False;
  Remaining := CurrentPath;
  while Remaining <> '' do
  begin
    SepPos := Pos(';', Remaining);
    if SepPos > 0 then
    begin
      Segment := Copy(Remaining, 1, SepPos - 1);
      Delete(Remaining, 1, SepPos);
    end
    else
    begin
      Segment := Remaining;
      Remaining := '';
    end;

    TrimmedSegment := Trim(Segment);
    if TrimmedSegment <> '' then
    begin
      if CompareText(NormalizePathEntry(TrimmedSegment), TargetDir) = 0 then
        Changed := True
      else if UpdatedPath = '' then
        UpdatedPath := TrimmedSegment
      else
        UpdatedPath := UpdatedPath + ';' + TrimmedSegment;
    end;
  end;

  if Changed then
    RegWriteExpandStringValue(RootKey, Subkey, 'Path', UpdatedPath);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromPath(ExpandConstant('{app}'));
end;
