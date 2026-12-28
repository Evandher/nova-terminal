; Build with scripts/installer.ps1 from a verified portable package.
[Setup]
AppId=Evandher.NovaTerminal
AppName=Nova Terminal
AppVersion={#NovaVersion}
AppPublisher=Evandher
AppPublisherURL=https://github.com/Evandher/nova-terminal
AppSupportURL=https://github.com/Evandher/nova-terminal/issues
AppUpdatesURL=https://github.com/Evandher/nova-terminal/releases
VersionInfoVersion={#NovaVersion}.0
VersionInfoProductName=Nova Terminal
VersionInfoDescription=Nova Terminal Setup
PrivilegesRequired=lowest
MinVersion=10.0.22000
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DefaultDirName={localappdata}\Programs\Nova Terminal
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
UninstallDisplayName=Nova Terminal
UninstallDisplayIcon={app}\NovaTerminal.exe
SetupIconFile=..\assets\nova.ico
WizardStyle=modern dynamic windows11
WizardSmallImageFile=..\assets\nova.png
WizardBackColorDynamicDark=#16171F
ShowLanguageDialog=auto
Compression=lzma2
SolidCompression=yes
OutputBaseFilename=NovaTerminal-Setup-win11-x64
; Never ask Restart Manager to terminate shells or programs with unsaved files.
CloseApplications=no
RestartApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Messages]
en.WizardSelectTasks=Install Nova Terminal
en.SelectTasksDesc=Ready to install for your Windows account
en.SelectTasksLabel2=Open Nova Terminal from Start after setup. If Nova is already running, save your work and close it first.
es.WizardSelectTasks=Instalar Nova Terminal
es.SelectTasksDesc=Instalación para tu cuenta de Windows
es.SelectTasksLabel2=Podrás abrir Nova Terminal desde Inicio. Si ya tienes Nova abierta, guarda tu trabajo y ciérrala antes de continuar.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The build script stages a clean distribution. Never include or delete data\.
Source: "{#Payload}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\Nova Terminal"; Filename: "{app}\NovaTerminal.exe"; WorkingDir: "{userdocs}"; AppUserModelID: "Evandher.NovaTerminal"
Name: "{userdesktop}\Nova Terminal"; Filename: "{app}\NovaTerminal.exe"; WorkingDir: "{userdocs}"; AppUserModelID: "Evandher.NovaTerminal"; Tasks: desktopicon

[Run]
Filename: "{app}\NovaTerminal.exe"; WorkingDir: "{userdocs}"; Description: "{cm:LaunchProgram,Nova Terminal}"; Flags: nowait postinstall skipifsilent
