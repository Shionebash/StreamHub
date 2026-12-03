; Inno Setup 6 script for StreamHub (Windows x64)
; Compiles a per-user installer by default so silent auto-updates never require UAC.

#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif

#ifndef MyOutputBaseFilename
  #define MyOutputBaseFilename "StreamHub-Setup-v1.0"
#endif

#define MyAppName "StreamHub"
#define MyAppPublisher "Shionebash"
#define MyAppURL "https://github.com/Shionebash/StreamHub"
#define MyAppExeName "streamhub.exe"

[Setup]
AppId={{8C9E5B3A-4D21-4F7C-9E12-6A3F1B2C8D90}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename={#MyOutputBaseFilename}
SetupIconFile=..\assets\logo.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=force
CloseApplicationsFilter={#MyAppExeName}
RestartApplications=no

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Types]
Name: "full"; Description: "Instalación completa (StreamHub + Streamlink + mpv)"
Name: "compact"; Description: "Instalación compacta (StreamHub + Streamlink)"
Name: "custom"; Description: "Instalación personalizada"; Flags: iscustom

[Components]
Name: "core"; Description: "StreamHub + libmpv + Streamlink (requerido)"; Types: full compact custom; Flags: fixed
Name: "mpv"; Description: "mpv (reproductor externo y modo cuadrícula)"; Types: full

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\streamhub.exe"; DestDir: "{app}"; Components: core; Flags: ignoreversion
Source: "..\libmpv\libmpv-2.dll"; DestDir: "{app}"; Components: core; Flags: ignoreversion
Source: "..\deps\streamlink\*"; DestDir: "{app}\tools\streamlink"; Components: core; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\deps\mpv\*"; DestDir: "{app}\tools\mpv"; Components: mpv; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
