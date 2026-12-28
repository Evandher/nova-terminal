param([string]$Executable = (Join-Path $PSScriptRoot '..\dist\NovaTerminal.exe'),[switch]$Visible,[ValidateSet('workspace','palette','markdown','split','appearance','creator','bosque','alba','git','library')][string]$Review='workspace')
$ErrorActionPreference='Stop'
$exe=(Resolve-Path -LiteralPath $Executable).Path
$folder=Split-Path -Parent $exe
$started=Get-Date
$launch=[Diagnostics.Stopwatch]::StartNew()
$arguments=if($Visible){@('--benchmark')}else{@('--benchmark','--unattended')}
if($Review -ne 'workspace'){$arguments+="--review=$Review"}
$launchInfo=[Diagnostics.ProcessStartInfo]::new()
$launchInfo.FileName=$exe
$launchInfo.WorkingDirectory=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$launchInfo.UseShellExecute=$false
$launchInfo.CreateNoWindow=$true
foreach($argument in $arguments){$launchInfo.ArgumentList.Add($argument)}
$process=[Diagnostics.Process]::Start($launchInfo)
$markerPath=Join-Path $folder 'data\startup-ms.txt'
do{
    $process.Refresh()
    if($process.HasExited){throw 'Application exited before measurement; check data/error.log'}
    $marker=Get-Item -LiteralPath $markerPath -ErrorAction SilentlyContinue
    if($marker -and $marker.LastWriteTimeUtc -ge $started.ToUniversalTime()){break}
    Start-Sleep -Milliseconds 10
}while($launch.ElapsedMilliseconds -lt 5000)
if(-not $marker -or $marker.LastWriteTimeUtc -lt $started.ToUniversalTime()){throw 'No new framebuffer was presented; refusing to reuse a stale startup measurement.'}
$launchMs=[Math]::Round($launch.Elapsed.TotalMilliseconds,1)
if($launch.ElapsedMilliseconds -lt 5000){Start-Sleep -Milliseconds (5000-$launch.ElapsedMilliseconds)}
$process.Refresh()
$cpuStart=$process.TotalProcessorTime.TotalSeconds
$sample=[Diagnostics.Stopwatch]::StartNew()
Start-Sleep -Seconds 10
$process.Refresh()
$cpu=($process.TotalProcessorTime.TotalSeconds-$cpuStart)/$sample.Elapsed.TotalSeconds*100
$result=[ordered]@{
    date=$started.ToString('o')
    os=[Environment]::OSVersion.VersionString
    logical_processors=[Environment]::ProcessorCount
    working_set_mib=[Math]::Round($process.WorkingSet64/1MB,2)
    private_bytes_mib=[Math]::Round($process.PrivateMemorySize64/1MB,2)
    cpu_percent_one_core=[Math]::Round($cpu,3)
    cpu_percent_machine=[Math]::Round($cpu/[Environment]::ProcessorCount,3)
    startup_to_first_present_ms=[int](Get-Content -LiteralPath (Join-Path $folder 'data\startup-ms.txt'))
    launch_to_frame_signal_ms=$launchMs
    sample_seconds=[Math]::Round($sample.Elapsed.TotalSeconds,2)
    executable_bytes=(Get-Item -LiteralPath $exe).Length
    excludes_children=$true
    window_visible=[bool]$Visible
}
$json=$result|ConvertTo-Json
$json|Set-Content -LiteralPath (Join-Path $folder 'benchmark.json') -Encoding utf8
Write-Output $json
if(-not $process.WaitForExit(30000)){throw 'Benchmark mode did not exit within 45 seconds; application left running for inspection'}
$diagnostics=Get-Content -LiteralPath (Join-Path $folder 'data\render-diagnostics.txt') -TotalCount 1
if($diagnostics -match '^Frames: (\d+)'){$result.frames_total=[int]$Matches[1]}
$result.review=$Review
$result|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $folder "benchmark-$Review.json") -Encoding utf8
Copy-Item -LiteralPath (Join-Path $folder 'data\render-check.bmp') -Destination (Join-Path $folder "review-$Review.bmp") -Force
