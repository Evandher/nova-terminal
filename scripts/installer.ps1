# Run with PowerShell 7. Inputs are the ZIP and SHA256SUMS.txt from build.ps1 -Release.
param([string]$PackageDir = "$PSScriptRoot\..", [switch]$FetchCompiler)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path "$PSScriptRoot\..").Path
$compiler = Join-Path $repo '.tools\inno-7.1.1'
$iscc = Join-Path $compiler 'ISCC.exe'
if (!(Test-Path -LiteralPath $iscc)) {
    if (!$FetchCompiler) { throw 'Inno Setup missing. Use -FetchCompiler for a project-local copy.' }
    $bootstrap = Join-Path $repo '.tools\innosetup-7.1.1-x64.exe'
    New-Item -ItemType Directory -Force -Path "$repo\.tools" | Out-Null
    Invoke-WebRequest 'https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe' -OutFile $bootstrap -MaximumRetryCount 2
    if ((Get-FileHash $bootstrap).Hash -ne '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0') {
        throw 'Inno Setup compiler checksum mismatch'
    }
    $signature = Get-AuthenticodeSignature -FilePath $bootstrap
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notlike 'CN=Pyrsys B.V.,*') {
        throw 'Inno Setup compiler signature mismatch'
    }
    $options = '/PORTABLE=1 /CURRENTUSER /VERYSILENT /SUPPRESSMSGBOXES /NOICONS /NORESTART /DIR="' + $compiler + '"'
    $process = Start-Process $bootstrap -ArgumentList $options -WindowStyle Hidden -PassThru -Wait
    if ($process.ExitCode -ne 0) { throw "Compiler extraction failed ($($process.ExitCode))" }
}

$version = [regex]::Match((Get-Content "$repo\Cargo.toml" -Raw), '(?m)^version = "(\d+\.\d+\.\d+)"').Groups[1].Value
if (!$version) { throw 'Missing numeric package version' }
$zip = Join-Path $PackageDir 'NovaTerminal-win11-x64.zip'
$sums = Get-Content -LiteralPath (Join-Path $PackageDir 'SHA256SUMS.txt')
function Confirm-PackageFile([string]$File) {
    $hash = (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash.ToLowerInvariant()
    if ("$hash  $(Split-Path -Leaf $File)" -notin $sums) { throw "Unexpected SHA-256 for $File" }
    Write-Output "$hash  $(Split-Path -Leaf $File)"
}
Confirm-PackageFile $zip
# Each run uses an empty staging directory, never a developer's live dist folder.
$out = Join-Path $repo 'target\installer'
$stage = Join-Path $out ([guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage -Force | Out-Null
try {
    [IO.Compression.ZipFile]::ExtractToDirectory($zip, $stage)
    Confirm-PackageFile "$stage\NovaTerminal.exe"
    foreach ($item in 'shell\nova.ps1','shell\nova.bash','LICENSE','docs\THIRD_PARTY_LICENSES.txt') {
        if (!(Test-Path -LiteralPath "$stage\$item" -PathType Leaf)) { throw "Missing $item" }
    }
    $allowed = 'NovaTerminal.exe','shell','docs','README.md','TRACKER.md','AGENTS.md','PERFORMANCE.md','LICENSE','CHANGELOG.md','CONTRIBUTING.md','SECURITY.md'
    foreach ($item in Get-ChildItem -Force -LiteralPath $stage) {
        if ($item.Name -notin $allowed) { throw "Unexpected package item $($item.Name)" }
    }
    & $iscc /Qp "/DNovaVersion=$version" "/DPayload=$stage" "/O$out" "$repo\installer\NovaTerminal.iss"
    if ($LASTEXITCODE -ne 0) { throw "Installer compilation failed ($LASTEXITCODE)" }
    $name = 'NovaTerminal-Setup-win11-x64.exe'
    $hash = (Get-FileHash "$out\$name" -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $name" | Set-Content -Encoding ascii -LiteralPath "$out\$name.sha256"
    Get-Item "$out\$name","$out\$name.sha256" | Select-Object FullName,Length
} finally {
    if ((Split-Path -Parent (Resolve-Path -LiteralPath $stage).Path) -eq $out) {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}
