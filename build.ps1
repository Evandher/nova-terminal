param([switch]$Test, [switch]$Release)
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
if(Test-Path -LiteralPath "$PSScriptRoot\.tools\cargo\bin\cargo.exe"){
    $env:CARGO_HOME="$PSScriptRoot\.tools\cargo"
    $env:RUSTUP_HOME="$PSScriptRoot\.tools\rustup"
    $env:PATH="$env:CARGO_HOME\bin;$env:PATH"
}
if(-not(Get-Command cargo -ErrorAction SilentlyContinue)){throw 'Install Rust stable x64 MSVC or use the project-local .tools toolchain.'}
# Use an existing compiler and SDK; never install or change global configuration.
if(-not $env:LIB){
    $compilerRoots=@("${env:ProgramFiles(x86)}\Microsoft Visual Studio\2019\BuildTools\VC\Tools\MSVC","$env:ProgramFiles\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC","$env:ProgramFiles\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC","$env:ProgramFiles\Microsoft Visual Studio\18\Community\VC\Tools\MSVC")
    $compilerRoots+=@("$env:ProgramFiles\Microsoft Visual Studio\2022\Enterprise\VC\Tools\MSVC","$env:ProgramFiles\Microsoft Visual Studio\2022\Professional\VC\Tools\MSVC","$env:ProgramFiles\Microsoft Visual Studio\18\Enterprise\VC\Tools\MSVC","$env:ProgramFiles\Microsoft Visual Studio\18\Professional\VC\Tools\MSVC")
    $versions=@(foreach($root in $compilerRoots){if(Test-Path -LiteralPath $root){Get-ChildItem -LiteralPath $root -Directory}})
    $vc=($versions|Sort-Object {[version]$_.Name}|Select-Object -Last 1).FullName
    $sdk="${env:ProgramFiles(x86)}\Windows Kits\10"
    $sdkVersion=(Get-ChildItem -LiteralPath "$sdk\Lib" -Directory|Sort-Object {[version]$_.Name}|Select-Object -Last 1).Name
    if(-not $vc -or -not $sdkVersion){throw 'Visual C++ Build Tools and Windows SDK are required.'}
    $env:PATH="$vc\bin\Hostx64\x64;$sdk\bin\$sdkVersion\x64;$env:PATH"
    $env:LIB="$vc\lib\x64;$sdk\Lib\$sdkVersion\ucrt\x64;$sdk\Lib\$sdkVersion\um\x64"
    $env:INCLUDE="$vc\include;$sdk\Include\$sdkVersion\ucrt;$sdk\Include\$sdkVersion\um;$sdk\Include\$sdkVersion\shared"
}
if($Test){cargo test --locked -- --test-threads=1;if($LASTEXITCODE -ne 0){exit $LASTEXITCODE};cargo clippy --locked --all-targets -- -D warnings;if($LASTEXITCODE -ne 0){exit $LASTEXITCODE}}
if($Release){
    cargo build --locked --release;if($LASTEXITCODE -ne 0){exit $LASTEXITCODE}
    New-Item -ItemType Directory -Path "$PSScriptRoot\dist" -Force|Out-Null
    Copy-Item -LiteralPath "$PSScriptRoot\target\release\nova-terminal.exe" -Destination "$PSScriptRoot\dist\NovaTerminal.exe" -Force
    Copy-Item -LiteralPath "$PSScriptRoot\shell" -Destination "$PSScriptRoot\dist" -Recurse -Force
    Copy-Item -LiteralPath "$PSScriptRoot\README.md","$PSScriptRoot\TRACKER.md" -Destination "$PSScriptRoot\dist" -Force
    & "$PSScriptRoot\scripts\package.ps1"
}elseif(-not $Test){cargo build}
