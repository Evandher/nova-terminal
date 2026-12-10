$esc = [char]27
[Console]::Write("${esc}[?1049h${esc}[2J${esc}[H${esc}[38;2;255;128;64mNOVA_TUI_READY áλ中${esc}[0m`r`n")
$key = [Console]::ReadKey($true)
[Console]::Write("NOVA_KEY_$($key.Key)`r`nSIZE=$([Console]::WindowWidth)x$([Console]::WindowHeight)`r`n")
$null = [Console]::ReadKey($true)
[Console]::Write("${esc}[?1049lNOVA_TUI_DONE`r`n")
