; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/06 02:36:27.509659
;+ Revised: 	2026/12/25 00:04:31.941554
; ------------------------------------------------------------------------------

; The Windows installer of the Rust app (Inno Setup 6), built by packaging/windows/build-installer.py, which passes
; every define below. For all users, into Program Files with administrator rights; Setup's question (or /CURRENTUSER)
; offers this user alone instead, into %LOCALAPPDATA%\Programs\Timtapper. The program is the portable exe renamed timtapper.exe, so the in-app updater replaces it in place.
;
; Never change AppId: it is the Python app's (its scripts/timtapper.iss, in the 1.5.0 sources), so this installer upgrades a Python install in
; place, and Windows matches every later upgrade on it. An upgrade keeps the mode and folder the copy has:
; PrivilegesRequiredOverridesAllowed must allow the dialog, or Setup ignores UsePreviousPrivileges and an upgrade of a
; per-user copy (every one before 2.8.0, unless its owner chose otherwise) would become a second, all-users one.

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
PrivilegesRequired=admin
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
; the Python app's own files (the 1.5.0 build's top level, by name), only where that app is installed: its marker
; serious_python_windows_plugin.dll is there (deleted last). Nothing else is ever deleted, so a folder of the
; person's choosing (Downloads, the Desktop) keeps every file of theirs, on a first install or any later one (until
; 2.4.0 an upgrade cleared the whole folder Windows' record named)
Type: filesandordirs; Name: "{app}\app"; Check: PythonAppHere
Type: filesandordirs; Name: "{app}\data"; Check: PythonAppHere
Type: filesandordirs; Name: "{app}\DLLs"; Check: PythonAppHere
Type: filesandordirs; Name: "{app}\Lib"; Check: PythonAppHere
Type: filesandordirs; Name: "{app}\site-packages"; Check: PythonAppHere
Type: files; Name: "{app}\battery_plus_plugin.dll"; Check: PythonAppHere
Type: files; Name: "{app}\connectivity_plus_plugin.dll"; Check: PythonAppHere
Type: files; Name: "{app}\dart_bridge.dll"; Check: PythonAppHere
Type: files; Name: "{app}\dartjni.dll"; Check: PythonAppHere
Type: files; Name: "{app}\flutter_windows.dll"; Check: PythonAppHere
Type: files; Name: "{app}\msvcp140.dll"; Check: PythonAppHere
Type: files; Name: "{app}\pasteboard_plugin.dll"; Check: PythonAppHere
Type: files; Name: "{app}\python3.dll"; Check: PythonAppHere
Type: files; Name: "{app}\python314.dll"; Check: PythonAppHere
Type: files; Name: "{app}\screen_retriever_windows_plugin.dll"; Check: PythonAppHere
Type: files; Name: "{app}\share_plus_plugin.dll"; Check: PythonAppHere
Type: files; Name: "{app}\url_launcher_windows_plugin.dll"; Check: PythonAppHere
Type: files; Name: "{app}\vcruntime140.dll"; Check: PythonAppHere
Type: files; Name: "{app}\vcruntime140_1.dll"; Check: PythonAppHere
Type: files; Name: "{app}\window_manager_plugin.dll"; Check: PythonAppHere
Type: files; Name: "{app}\serious_python_windows_plugin.dll"; Check: PythonAppHere

[UninstallDelete]
; what an in-app update leaves when this user couldn't delete it (an all-users install: the old program, moved aside
; while it ran, is deleted only by an administrator) or when it stopped midway
Type: files; Name: "{app}\timtapper.exe.old"
Type: files; Name: "{app}\timtapper.exe.old-*"
Type: files; Name: "{app}\timtapper.exe.new"
Type: files; Name: "{app}\timtapper.exe.staged"
; what the updater's administrator step says of a failure
Type: files; Name: "{app}\timtapper-update-*.helper.txt"
; the folder itself, once empty: until 2.4.0 [InstallDelete] took the uninstall log too, so an install upgraded
; then never recorded creating the folder and the uninstaller would leave it behind. Now the log is kept and Inno
; appends to it (UninstallLogMode=append, the default, same AppId): a Python install's old entries stay in it and
; are skipped at uninstall, their files being gone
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
// True when the Python app is installed in the folder being installed into: its runtime's plugin is there. Inno
// evaluates each entry's Check as it comes to it, so the marker is the last entry deleted.
function PythonAppHere(): Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\serious_python_windows_plugin.dll'));
end;
