; EasyCraftEL – installationsprogram (Inno Setup 6).
; Bygg med installer\bygg.ps1, som först bygger programmet med EasyEL Demos menyer,
; symboler, ritramar, ikoner och exempelritningar inbyggda och sedan detta skript.
#define AppName "EasyCraftEL"
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId={{554BDB6B-3BAC-44F9-A816-9CE4478BA6FA}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppName}
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; Installeras för den egna användaren utan administratör; går att välja för alla.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=ut
OutputBaseFilename={#AppName}-{#AppVersion}-setup
SetupIconFile=EasyCraftEL.ico
UninstallDisplayIcon={app}\EasyCraftEL.ico
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes
CloseApplications=yes

[Languages]
Name: "swedish"; MessagesFile: "compiler:Languages\Swedish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\ritstudio.exe"; DestDir: "{app}"; DestName: "EasyCraftEL.exe"; Flags: ignoreversion
Source: "EasyCraftEL.ico"; DestDir: "{app}"; Flags: ignoreversion
; Hjälpen och övningstipsen som menyerna öppnar (Opendoc), från EasyEL Demo.
Source: "..\EasyEL Demo\FastELH.chm"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\EasyEL Demo\Symbol\Ovning\Elektroteknik\*"; Excludes: "*.fcw,ovn*"; DestDir: "{app}\Symbol\Ovning\Elektroteknik"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\EasyCraftEL.exe"; IconFilename: "{app}\EasyCraftEL.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\EasyCraftEL.exe"; IconFilename: "{app}\EasyCraftEL.ico"; Tasks: desktopicon

[Registry]
; EasyCraftEL i "Öppna med" för FCW, DWG och DXF. Standardprogrammet för filtypen
; (till exempel EasyEL för .fcw) ändras inte.
Root: HKA; Subkey: "Software\Classes\EasyCraftEL.Ritning"; ValueType: string; ValueName: ""; ValueData: "Ritning"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\EasyCraftEL.Ritning\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\EasyCraftEL.ico"
Root: HKA; Subkey: "Software\Classes\EasyCraftEL.Ritning\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\EasyCraftEL.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.fcw\OpenWithProgids"; ValueType: string; ValueName: "EasyCraftEL.Ritning"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.dwg\OpenWithProgids"; ValueType: string; ValueName: "EasyCraftEL.Ritning"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.dxf\OpenWithProgids"; ValueType: string; ValueName: "EasyCraftEL.Ritning"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Applications\EasyCraftEL.exe\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\EasyCraftEL.ico"; Flags: uninsdeletekey

[Run]
Filename: "{app}\EasyCraftEL.exe"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

