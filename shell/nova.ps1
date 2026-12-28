# Session-local hooks. Do not modify user profiles or PSReadLine key bindings.
[Console]::InputEncoding = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
$global:OutputEncoding = [Console]::OutputEncoding
Import-Module PSReadLine -ErrorAction Continue
if (Get-Module PSReadLine) {
    if ($env:NOVA_TEST -eq '1') {
        Set-PSReadLineOption -HistorySaveStyle SaveNothing
    } elseif ($env:NOVA_DATA_DIR) {
        Set-PSReadLineOption -HistorySavePath (Join-Path $env:NOVA_DATA_DIR "powershell-$($PSVersionTable.PSEdition)-history.txt")
    }
}
function global:prompt {
    $novaOk = $?
    $novaCode = if ($novaOk) { 0 } else { 1 }
    [Console]::Write("$([char]27)]777;end;$novaCode$([char]7)")
    $novaCwd = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($executionContext.SessionState.Path.CurrentLocation.Path))
    [Console]::Write("$([char]27)]777;cwd;$novaCwd$([char]7)")
    # Only style the shell prompt. PSReadLine owns editing and all terminal input.
    $esc = [char]27
    "${esc}[35m$($executionContext.SessionState.Path.CurrentLocation)${esc}[0m ${esc}[35m>${esc}[0m "
}
if (Get-Command PSConsoleHostReadLine -ErrorAction SilentlyContinue) {
    $novaOriginalReadLine = (Get-Item Function:\PSConsoleHostReadLine).ScriptBlock
    Set-Item Function:\global:PSConsoleHostReadLine -Value {
        $line = & $novaOriginalReadLine
        $encoded = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($line))
        [Console]::Write("$([char]27)]777;begin;$encoded$([char]7)")
        $line
    }.GetNewClosure()
}
