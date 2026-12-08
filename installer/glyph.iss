; Inno Setup script for Glyph Terminal (Windows)
; Compiles with: ISCC.exe /DAppVersion=<version> installer\glyph.iss
; Docs: https://jrsoftware.org/ishelp/

#define MyAppName "Glyph Terminal"
#define MyAppExeName "glyph-terminal.exe"
#define MyAppPublisher "Maalfer"
#define MyAppURL "https://github.com/Maalfer/glyph"

; Version is injected from CI; fall back to a placeholder for local builds
#ifndef AppVersion
#define AppVersion "0.0.0"
#endif

[Setup]
; Fixed GUID so upgrades are detected as the same product
AppId={{A0C06FD1-7429-445F-82B5-A5F773E64A3D}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppVerName={#MyAppName} {#AppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
; {autopf} = Program Files when elevated, %LOCALAPPDATA%\Programs when per-user
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
; Let users without admin rights install per-user
PrivilegesRequiredOverridesAllowed=dialog commandline
UninstallDisplayIcon={app}\{#MyAppExeName}
OutputDir=..\dist
OutputBaseFilename=glyph-terminal-{#AppVersion}-windows-x86_64-setup
SetupIconFile=..\assets\glyph.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
#if FileExists(AddBackslash(CompilerPath) + "Languages\Spanish.isl")
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
#endif
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent
