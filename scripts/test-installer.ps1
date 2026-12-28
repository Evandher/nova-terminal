# Deliberately limited to a clean Windows runner. Never install into a developer profile.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:NOVA_TEST_RUNNER -ne 'github-hosted') {
    throw 'Run only on a disposable GitHub-hosted Windows runner'
}
$root = Join-Path $env:LOCALAPPDATA 'Programs\Nova Terminal'
$entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Evandher.NovaTerminal_is1'
$start = Join-Path ([Environment]::GetFolderPath('Programs')) 'Nova Terminal.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Nova Terminal.lnk'
foreach ($path in $root,$entry,$start,$desktop) {
    if (Test-Path -LiteralPath $path) { throw "Existing installation at $path" }
}
$setup = "$PSScriptRoot\..\target\installer\NovaTerminal-Setup-win11-x64.exe"
$exe = "$root\NovaTerminal.exe"
function Invoke-SetupStep([string]$File, [string]$Options) {
    $proc = Start-Process -FilePath $File -WindowStyle Hidden -Wait -PassThru -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $Options"
    if ($proc.ExitCode -ne 0) { throw "$File exited with $($proc.ExitCode)" }
}
function Confirm-Installed {
    if ((Get-ItemProperty $entry).DisplayName -ne 'Nova Terminal') { throw 'Missing Uninstall entry' }
    $shell = New-Object -ComObject WScript.Shell
    if (!(Test-Path -LiteralPath $start) -or $shell.CreateShortcut($start).TargetPath -ne $exe) { throw 'Invalid Start shortcut' }
    $hash = (Get-FileHash -LiteralPath $exe).Hash
    if ("$hash  NovaTerminal.exe" -notin (Get-Content "$PSScriptRoot\..\SHA256SUMS.txt")) { throw 'Different executable' }
    foreach ($path in 'shell\nova.bash','shell\nova.ps1','docs\THIRD_PARTY_LICENSES.txt') {
        if (!(Test-Path -LiteralPath "$root\$path")) { throw "Missing $path" }
    }
}
$fixtures = 'session.toml','themes\local.toml','workspaces\project\history.txt'
function Confirm-Preserved {
    foreach ($path in $fixtures) {
        if ((Get-Content -Raw -LiteralPath "$root\data\$path") -cne "keep-$path") { throw "User data changed at $path" }
    }
}

Invoke-SetupStep $setup '/LANG=es'
Confirm-Installed
if ((Test-Path $desktop) -or (Test-Path "$root\data")) { throw 'Unexpected shortcut or user data' }
foreach ($path in $fixtures) {
    New-Item -Path (Split-Path -Parent "$root\data\$path") -ItemType Directory -Force | Out-Null
    Set-Content -LiteralPath "$root\data\$path" -Value "keep-$path" -NoNewline
}
Invoke-SetupStep $setup '/LANG=en /TASKS=desktopicon'
Confirm-Installed
Confirm-Preserved
if (!(Test-Path -LiteralPath $desktop)) { throw 'Missing optional desktop shortcut' }
Invoke-SetupStep "$root\unins000.exe" ''
Confirm-Preserved
foreach ($path in $start,$desktop,$entry,$exe,"$root\shell\nova.ps1") {
    if (Test-Path -LiteralPath $path) { throw "Uninstall left $path" }
}
Write-Output 'Install, reinstall, shortcut selection, uninstall and retention passed.'
