; Inno Setup script of Doxaiz's Windows installer. scripts/build.sh runs it
; when ISCC.exe (Inno Setup 6) is installed:
;   ISCC /DVersion=<version> /DSource=<package folder> /DOutput=<folder> /DArch=<x86_64|aarch64> magnetite.iss
;
; Asks whether to install for all users (the default: administrator rights,
; Program Files, as other browsers do) or for the current user only (no
; rights needed, %LOCALAPPDATA%\Programs), and then for the folder. Silent:
; /ALLUSERS or /CURRENTUSER, and /DIR=<folder>. Each user's data
; (%LOCALAPPDATA%\Doxaiz) is a different folder and stays on uninstall.

#ifndef Version
  #error Pass /DVersion=<version>
#endif
#ifndef Source
  #error Pass /DSource=<package folder>
#endif
#ifndef Output
  #define Output "."
#endif
#ifndef Arch
  #define Arch "x86_64"
#endif

[Setup]
; Never change the AppId after a release: updates and uninstall find the
; installed copy by it.
AppId={{C2C9D80F-58FE-4230-BB49-EDA533EFF45A}
AppName=Doxaiz
AppVersion={#Version}
AppPublisher=Doxaiz contributors
AppPublisherURL=https://github.com/Doxaiz/Doxaiz-browser
AppSupportURL=https://github.com/Doxaiz/Doxaiz-browser/issues
DefaultDirName={autopf}\Doxaiz
DefaultGroupName=Doxaiz
DisableProgramGroupPage=yes
; The folder is asked for at a first install; an update goes where the
; installed copy is, for the users it was installed for.
DisableDirPage=auto
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog commandline
UsePreviousPrivileges=yes
LicenseFile={#Source}\LICENSE
SetupIconFile={#Source}\doxaiz.ico
UninstallDisplayIcon={app}\doxaiz.ico
UninstallDisplayName=Doxaiz
OutputDir={#Output}
OutputBaseFilename=Doxaiz-{#Version}-windows-{#Arch}-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Chromium supports Windows 10 and later.
MinVersion=10.0
#if Arch == "aarch64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif
; A running Doxaiz holds only some of its files open: installing or
; uninstalling under it leaves a window without its pages and icon. Both
; ask to close it first ([Code] below), by the names it holds while it
; runs (crates/engine/src/win/running.rs).
CloseApplications=yes
RestartApplications=no

[Languages]
; Russian is the primary UI language; Windows selects English on English systems.
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
; magnetite.exe is CEF's bootstrap and carries CEF's icon: the shortcuts name ours.
Name: "{autoprograms}\Doxaiz"; Filename: "{app}\magnetite.exe"; IconFilename: "{app}\doxaiz.ico"
Name: "{autodesktop}\Doxaiz"; Filename: "{app}\magnetite.exe"; IconFilename: "{app}\doxaiz.ico"; Tasks: desktopicon

[Registry]
; Doxaiz as a browser Windows can offer as the default: for all users
; (HKLM) or this one (HKCU), as it is installed (HKA).
; Windows starts it with the link after --single-argument: whatever the link
; looks like, it is then one argument and never an option.
Root: HKA; Subkey: "Software\Classes\DoxaizURL"; ValueType: string; ValueData: "Doxaiz URL"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\DoxaizURL"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\DoxaizURL\DefaultIcon"; ValueType: string; ValueData: "{app}\magnetite.exe,0"
; What Windows calls the program in its list of default apps.
Root: HKA; Subkey: "Software\Classes\DoxaizURL\Application"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Doxaiz"
Root: HKA; Subkey: "Software\Classes\DoxaizURL\Application"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\magnetite.exe,0"
Root: HKA; Subkey: "Software\Classes\DoxaizURL\Application"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A fast, open-source browser built around a sidebar."
Root: HKA; Subkey: "Software\Classes\DoxaizURL\shell\open\command"; ValueType: string; ValueData: """{app}\magnetite.exe"" --single-argument %1"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz"; ValueType: string; ValueData: "Doxaiz"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\DefaultIcon"; ValueType: string; ValueData: "{app}\magnetite.exe,0"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\shell\open\command"; ValueType: string; ValueData: """{app}\magnetite.exe"""
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Doxaiz"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A fast, open-source browser built around a sidebar."
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\magnetite.exe,0"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "DoxaizURL"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "DoxaizURL"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\Doxaiz\Capabilities\StartMenu"; ValueType: string; ValueName: "StartMenuInternet"; ValueData: "Doxaiz"
Root: HKA; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Doxaiz"; ValueData: "Software\Clients\StartMenuInternet\Doxaiz\Capabilities"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\magnetite.exe"; Description: "{cm:LaunchProgram,Doxaiz}"; Flags: nowait postinstall skipifsilent
; An update started by Doxaiz: back to where the user was. As the user
; who runs Doxaiz, also when the installer itself runs as an
; administrator: a browser must never run with those rights.
Filename: "{app}\magnetite.exe"; Flags: nowait runasoriginaluser; Check: IsUpdate

[Code]
// Doxaiz updates itself by running this installer with
//   /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /UPDATE=1
// (crates/app/src/update.rs). The installer then says that it stands ready
// (after Windows asked for an administrator, where the installed copy is
// one for all users), Doxaiz quits, and the installer goes on.

const
  // The names Doxaiz holds while it runs.
  RunningNames = 'DoxaizRunning,Global\DoxaizRunning';
  // The name Doxaiz looks for before it quits for an update.
  ReadyName = 'DoxaizUpdateReady';
  // How long an update waits for Doxaiz to quit, in milliseconds.
  QuitWait = 60000;

function IsUpdate: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

function InitializeSetup: Boolean;
var
  Waited: Integer;
begin
  Result := True;
  if IsUpdate then
  begin
    CreateMutex(ReadyName);
    Waited := 0;
    while CheckForMutexes(RunningNames) and (Waited < QuitWait) do
    begin
      Sleep(200);
      Waited := Waited + 200;
    end;
    if CheckForMutexes(RunningNames) then
      Result := False
    else
      // Its other processes end a moment after the window's.
      Sleep(1000);
    Exit;
  end;
  while CheckForMutexes(RunningNames) do
    if SuppressibleMsgBox(FmtMessage(SetupMessage(msgSetupAppRunningError), ['Doxaiz']),
         mbError, MB_OKCANCEL, IDCANCEL) <> IDOK then
    begin
      Result := False;
      Exit;
    end;
end;

function InitializeUninstall: Boolean;
begin
  Result := True;
  while CheckForMutexes(RunningNames) do
    if SuppressibleMsgBox(FmtMessage(SetupMessage(msgUninstallAppRunningError), ['Doxaiz']),
         mbError, MB_OKCANCEL, IDCANCEL) <> IDOK then
    begin
      Result := False;
      Exit;
    end;
end;
