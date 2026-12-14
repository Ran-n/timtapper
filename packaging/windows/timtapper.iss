; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/06 02:36:27.509659
;+ Revised: 	2026/12/14 19:42:35.101477
; ------------------------------------------------------------------------------

; The Windows installer of the Rust app (Inno Setup 6), built by packaging/windows/build-installer.py, which passes
; every define below. Per user, no elevation, into %LOCALAPPDATA%\Programs\Timtapper; the program is the portable
; exe renamed timtapper.exe, so the in-app updater replaces it in place.
;
; Never change AppId: it is the Python app's (scripts/timtapper.iss), so this installer upgrades a Python install in
; place, and Windows matches every later upgrade on it. A Python install made "for all users" (Python's installer
; allowed the choice) is upgraded where it is: PrivilegesRequiredOverridesAllowed allows the dialog, which
; UsePreviousPrivileges (on by default) needs to take effect.

#ifndef AppVersion
  #error AppVersion is not defined: build with packaging/windows/build-installer.py
#endif

[Setup]
AppId={{C05E84E0-BC94-4C61-91D8-AFDD3726A92E}
AppName=Timtapper
AppVersion={#AppVersion}
AppVerName=Timtapper {#AppVersion}
UninstallDisplayName=Timtapper
UninstallDisplayIcon={app}\timtapper.ico
AppPublisher=Breren
AppPublisherURL=https://github.com/Ran-n/timtapper
AppSupportURL=https://github.com/Ran-n/timtapper/issues
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\Timtapper
DefaultGroupName=Timtapper
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
CloseApplications=yes
RestartApplications=no
LicenseFile={#LicenseFile}
SetupIconFile=timtapper.ico
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBase}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; the Python app's files (the folder holds only the program: the data lives in %APPDATA%), only where this app was
; installed before: a fresh install into a folder of the person's own choosing (Downloads, the Desktop) deletes nothing
Type: filesandordirs; Name: "{app}\*"; Check: InstalledHereBefore

[UninstallDelete]
; what an in-app update leaves when this user couldn't delete it (an all-users install: the old program, moved aside
; while it ran, is deleted only by an administrator) or when it stopped midway
Type: files; Name: "{app}\timtapper.exe.old"
Type: files; Name: "{app}\timtapper.exe.old-*"
Type: files; Name: "{app}\timtapper.exe.new"
Type: files; Name: "{app}\timtapper.exe.staged"
; the folder itself: [InstallDelete] also takes the uninstall log, so after a reinstall the new log never recorded
; creating the folder and the uninstaller would leave it behind, empty
Type: dirifempty; Name: "{app}"

[Files]
Source: "{#ProgramFile}"; DestDir: "{app}"; DestName: "timtapper.exe"; Flags: ignoreversion
Source: "timtapper.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Timtapper"; Filename: "{app}\timtapper.exe"; IconFilename: "{app}\timtapper.ico"
Name: "{autodesktop}\Timtapper"; Filename: "{app}\timtapper.exe"; IconFilename: "{app}\timtapper.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\timtapper.exe"; Description: "{cm:LaunchProgram,Timtapper}"; Flags: nowait postinstall skipifsilent

[Code]
// True when Windows' record of this app (its AppId, in the mode being installed) names the folder being installed
// into: the folder is Timtapper's own, so the files of the version it replaces can go.
function InstalledHereBefore(): Boolean;
var
  Previous: String;
begin
  Result := RegQueryStringValue(HKA,
    'Software\Microsoft\Windows\CurrentVersion\Uninstall\{C05E84E0-BC94-4C61-91D8-AFDD3726A92E}_is1',
    'Inno Setup: App Path', Previous)
    and (CompareText(RemoveBackslashUnlessRoot(Previous), RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) = 0);
end;
