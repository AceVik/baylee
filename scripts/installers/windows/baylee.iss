; Inno Setup script for Baylee-Setup-<version>-<arch>.exe
; (cargo tools package installers passes the defines below).
;
;   Source   the unpacked package tree (target/package/baylee-client-<version>-<target>)
;   Version  the workspace version, e.g. 0.1.0-beta.5
;   Numeric  its numeric part as four numbers, e.g. 0.1.0.0 (the file version)
;   Arch     x64 or arm64
;   Icon     baylee.ico (beside this file)
;
; A per-user install: %LOCALAPPDATA%\Programs\Baylee, no administrator
; rights and no UAC prompt. The folder stays writable for its player, which
; is what lets the launcher install updates by itself (docs/releasing.md
; §"Desktop launcher and recovery"); a Program Files install would only link
; to the release page. The uninstall entry goes to HKCU and shows in
; Settings > Apps.

#ifndef Source
  #error Source is required
#endif
#ifndef Version
  #error Version is required
#endif
#ifndef Numeric
  #error Numeric is required
#endif
#ifndef Arch
  #error Arch is required
#endif
#ifndef Icon
  #error Icon is required
#endif

[Setup]
; Never change: the uninstall key and upgrade-in-place are keyed on it.
AppId={{01A111A7-93E6-7434-8D14-F893B3405EC8}
AppName=Baylee
AppVersion={#Version}
AppVerName=Baylee {#Version}
AppPublisher=Baylee (unofficial fan project)
AppPublisherURL=https://github.com/AceVik/baylee
AppSupportURL=https://github.com/AceVik/baylee/issues
AppUpdatesURL=https://github.com/AceVik/baylee/releases
VersionInfoVersion={#Numeric}
VersionInfoProductTextVersion={#Version}
DefaultDirName={localappdata}\Programs\Baylee
DefaultGroupName=Baylee
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
#if Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif
MinVersion=10.0
SetupIconFile={#Icon}
UninstallDisplayIcon={app}\baylee.ico
UninstallDisplayName=Baylee
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
; Baylee refuses a second instance anyway; this asks the player to quit it
; before files are replaced.
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; An older version's assets go first, so a font or file the new one dropped
; does not linger. The launcher's update state lives elsewhere (%LOCALAPPDATA%\baylee).
Type: filesandordirs; Name: "{app}\assets"

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#Icon}"; DestDir: "{app}"; DestName: "baylee.ico"; Flags: ignoreversion

[Icons]
; AppUserModelID: the one the running client claims (window_icon.rs), so its
; window joins the button a pinned shortcut makes rather than opening a
; second one; the launcher starts the client as another executable.
Name: "{userprograms}\Baylee"; Filename: "{app}\baylee-client.exe"; WorkingDir: "{app}"; IconFilename: "{app}\baylee.ico"; AppUserModelID: "AceVik.Baylee"
Name: "{userdesktop}\Baylee"; Filename: "{app}\baylee-client.exe"; WorkingDir: "{app}"; IconFilename: "{app}\baylee.ico"; AppUserModelID: "AceVik.Baylee"; Tasks: desktopicon

[Registry]
; The `baylee:` link scheme (docs/client/links.md §"Links from the
; website"), per user like the rest: the launcher gets the link as its
; argument and passes it to the client it starts, or hands it to the one
; already running. Removed with the installation.
Root: HKCU; Subkey: "Software\Classes\baylee"; ValueType: string; ValueName: ""; ValueData: "URL:Baylee"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\baylee"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\baylee\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\baylee.ico"
Root: HKCU; Subkey: "Software\Classes\baylee\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\baylee-client.exe"" ""%1"""

[Run]
Filename: "{app}\baylee-client.exe"; Description: "{cm:LaunchProgram,Baylee}"; Flags: nowait postinstall skipifsilent
