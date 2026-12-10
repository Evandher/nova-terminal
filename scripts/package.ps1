$ErrorActionPreference='Stop'
$project=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$dist=Join-Path $project 'dist'
$exe=Join-Path $dist 'NovaTerminal.exe'
if(-not(Test-Path -LiteralPath $exe)){throw 'Build the release executable before packaging.'}
foreach($name in @('README.md','TRACKER.md','AGENTS.md','PERFORMANCE.md','LICENSE','CHANGELOG.md','CONTRIBUTING.md','SECURITY.md')){
    $source=Join-Path $project $name
    if(Test-Path -LiteralPath $source){Copy-Item -LiteralPath $source -Destination $dist -Force}
}
if(Test-Path -LiteralPath (Join-Path $project 'docs')){Copy-Item -LiteralPath (Join-Path $project 'docs') -Destination $dist -Recurse -Force}
$items=@('NovaTerminal.exe','shell','docs','README.md','TRACKER.md','AGENTS.md','PERFORMANCE.md','LICENSE','CHANGELOG.md','CONTRIBUTING.md','SECURITY.md')|ForEach-Object{Join-Path $dist $_}|Where-Object{Test-Path -LiteralPath $_}
$archive=Join-Path $project 'NovaTerminal-win11-x64.zip'
Compress-Archive -LiteralPath $items -DestinationPath $archive -Force
$hashes=@(Get-FileHash -LiteralPath $exe -Algorithm SHA256;Get-FileHash -LiteralPath $archive -Algorithm SHA256)
$hashes|ForEach-Object{"$($_.Hash.ToLowerInvariant())  $(Split-Path -Leaf $_.Path)"}|Set-Content -LiteralPath (Join-Path $project 'SHA256SUMS.txt') -Encoding ascii
Get-Item -LiteralPath $exe,$archive|Select-Object FullName,Length
# Only named distribution files are packaged. User data, history, source, toolchain
# and build caches are deliberately excluded from the archive.
