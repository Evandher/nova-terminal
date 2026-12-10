$ErrorActionPreference='Stop'
$project=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
Set-Location -LiteralPath $project
$cargo='cargo'
if(Test-Path -LiteralPath "$project\.tools\cargo\bin\cargo.exe"){
    $env:CARGO_HOME="$project\.tools\cargo"
    $env:RUSTUP_HOME="$project\.tools\rustup"
    $cargo="$env:CARGO_HOME\bin\cargo.exe"
}
$metadataText=& $cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc
if($LASTEXITCODE -ne 0){throw 'Cargo metadata failed. Fetch the locked dependencies first.'}
$metadata=$metadataText|ConvertFrom-Json
$nodes=@{};foreach($node in $metadata.resolve.nodes){$nodes[$node.id]=$node}
$reachable=[Collections.Generic.HashSet[string]]::new()
$queue=[Collections.Generic.Queue[string]]::new();$queue.Enqueue($metadata.resolve.root)
while($queue.Count){$id=$queue.Dequeue();if($reachable.Add($id)){foreach($dep in $nodes[$id].deps){$queue.Enqueue($dep.pkg)}}}
$text=[Text.StringBuilder]::new()
[void]$text.AppendLine('Nova Terminal — third-party notices')
[void]$text.AppendLine('Generated from the locked Windows dependency graph. Includes build-time dependencies conservatively.')
[void]$text.AppendLine('The project license does not replace these dependencies'' own licenses.')
$count=0
foreach($package in ($metadata.packages|Where-Object {$reachable.Contains($_.id) -and $_.id -ne $metadata.resolve.root}|Sort-Object name,version)){
    $root=Split-Path -Parent $package.manifest_path
    [void]$text.AppendLine("`n================================================================`n$($package.name) $($package.version)")
    [void]$text.AppendLine("SPDX: $($package.license)`nSource: $($package.repository)")
    $files=@(& rg --files --hidden $root | Where-Object {(Split-Path -Leaf $_) -match '(?i)(licen[cs]e|copying|notice|^ofl\.|^ufl\.)' -and $_ -notmatch '\.(rs|png|jpg|svg)$'})
    foreach($file in $files){
        $relative=[IO.Path]::GetRelativePath($root,$file)
        [void]$text.AppendLine("`n--- $relative ---")
        [void]$text.AppendLine([IO.File]::ReadAllText($file))
    }
    $count++
}
[IO.File]::WriteAllText((Join-Path $project 'docs\THIRD_PARTY_LICENSES.txt'),$text.ToString(),[Text.UTF8Encoding]::new($false))
Write-Output "Generated notices for $count locked dependency packages."
