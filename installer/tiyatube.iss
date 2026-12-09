; TiyaTube installer (Inno Setup 6)
; Build:  ISCC.exe /DAppVersion=1.0.1 installer\tiyatube.iss
;
; Installs per-user (%LOCALAPPDATA%\Programs\TiyaApps\TiyaTube) with no UAC prompt, or updates
; an extracted portable folder in-place when launched with /PORTABLEUPDATE=1.

#ifndef AppVersion
  #define AppVersion "1.0.5-beta.1"
#endif
#ifndef AppArch
  #define AppArch "x64compatible"
#endif
#ifndef OutputName
  #define OutputName "TiyaTube-Setup"
#endif
#ifndef ExePath
  #define ExePath "..\target\release\tiyatube.exe"
#endif

#define AppName "TiyaTube"
#define AppExe "tiyatube.exe"
#define AppPublisher "TiyaTube (Rituraj)"
#define AppId "{8D6E4A21-7B19-4C84-B3D9-4E81A2C390F2}"
#define Root ".."

[Setup]
AppId={{#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL=https://github.com/jcksprwx/TiyaTube
AppSupportURL=https://github.com/jcksprwx/TiyaTube/issues
AppUpdatesURL=https://github.com/jcksprwx/TiyaTube/releases
DefaultDirName={localappdata}\Programs\TiyaApps\{#AppName}
DefaultGroupName=TiyaApps\{#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=commandline
OutputDir={#Root}\dist
OutputBaseFilename={#OutputName}
SetupIconFile={#Root}\assets\tiyatube.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed={#AppArch}
ArchitecturesInstallIn64BitMode={#AppArch}
CloseApplications=yes
CloseApplicationsFilter={#AppExe}
RestartApplications=no
; Don't touch Start menu / ARP entries when updating a portable folder.
CreateUninstallRegKey=not IsPortableUpdate
Uninstallable=not IsPortableUpdate
DisableDirPage=auto

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked; Check: not IsPortableUpdate

; Per-user installation by default; user data under %APPDATA%\TiyaTube
; (settings.json, tiyatube.db, thumbnails, cache) is preserved on uninstall.
[Files]
Source: "{#ExePath}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\third_party\mpv\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\third_party\vulkan\vulkan-1.dll"; DestDir: "{app}\vulkan"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#Root}\third_party\vulkan\LICENSE.txt"; DestDir: "{app}\vulkan"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#Root}\third_party\smarttube-subtitles\*"; DestDir: "{app}\licenses\smarttube-subtitles"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#Root}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\RELEASE_NOTES.md"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\TiyaApps\{#AppName}"; Filename: "{app}\{#AppExe}"; Check: not IsPortableUpdate
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; tiyatube:// links (used by the browser userscript) open the app
Root: HKCU; Subkey: "Software\Classes\tiyatube"; ValueType: string; ValueName: ""; ValueData: "URL:TiyaTube"; Flags: uninsdeletekey; Check: not IsPortableUpdate
Root: HKCU; Subkey: "Software\Classes\tiyatube"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""; Check: not IsPortableUpdate
Root: HKCU; Subkey: "Software\Classes\tiyatube\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExe},0"; Check: not IsPortableUpdate
Root: HKCU; Subkey: "Software\Classes\tiyatube\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""; Check: not IsPortableUpdate

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
function IsPortableUpdate: Boolean;
begin
  Result := ExpandConstant('{param:PORTABLEUPDATE|0}') = '1';
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  AppDir: String;
  PortDir: String;
begin
  Result := '';
  if not IsPortableUpdate then
    Exit;
  PortDir := ExpandConstant('{param:DIR|}');
  if PortDir <> '' then
    AppDir := PortDir
  else
    AppDir := WizardDirValue;
  AppDir := AddBackslash(AppDir);
  if (not FileExists(AppDir + '{#AppExe}') and not FileExists(AppDir + 'streamtube.exe')) or
     (not FileExists(AppDir + 'tiyatube.portable') and not FileExists(AppDir + 'streamtube.portable') and not FileExists(AppDir + 'README.md')) then
    Result := 'Select the folder containing your extracted TiyaTube portable copy.';
end;
