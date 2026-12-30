# What the shell costs at rest, for itself and for the compositor, with and without the frame. Runs it with --try:
# the taskbar, the keys and the free space of the desktop stay as they are.
param([int]$Seconds = 8, [string]$Only = "")
$exe = "$PSScriptRoot\..\target\release\zerolestia.exe"; $cores = [Environment]::ProcessorCount
$env:ZEROLESTIA_HOME = "$env:TEMP\zerolestia-cost"; [void](New-Item -ItemType Directory -Force $env:ZEROLESTIA_HOME)
function Dwm { $p = Get-CimInstance Win32_Process -Filter "Name='dwm.exe'"; ($p | ForEach-Object { $_.KernelModeTime + $_.UserModeTime } | Measure-Object -Sum).Sum / 1e4 }
$modes = [ordered]@{ 'nothing' = ''; 'pills, no frame' = 'pills|false|live'; 'pills, frame' = 'pills|true|live'; 'united, frame' = 'united|true|live'; 'united, frame, solid' = 'united|true|solid' }
foreach ($m in $modes.Keys) {
  if ($Only -and $Only -ne $m) { continue }
  $p = $null
  if ($modes[$m]) {
    $s, $f, $g = $modes[$m].Split('|')
    "[general]`nwelcomed = true`n[look]`nglass = `"$g`"`n[bar]`nshape = `"$s`"`n[frame]`non = $f`n" | Out-File "$env:ZEROLESTIA_HOME\config.toml" -Encoding ascii
    $p = Start-Process $exe -ArgumentList '--try' -PassThru; Start-Sleep 5
  }
  $d0 = Dwm; if ($p) { $p.Refresh(); $c0 = $p.TotalProcessorTime.TotalMilliseconds }; $t = [Diagnostics.Stopwatch]::StartNew()
  Start-Sleep $Seconds
  $ms = $t.Elapsed.TotalMilliseconds; $d1 = Dwm; $own = ''
  if ($p) { $p.Refresh(); $own = ' | own {0:N3} %, {1:N1} MB private' -f (($p.TotalProcessorTime.TotalMilliseconds - $c0) / $ms * 100 / $cores), ($p.PrivateMemorySize64 / 1MB); & $exe --quit; Start-Sleep 1 }
  '{0,-22} dwm {1:N2} %{2}' -f $m, (($d1 - $d0) / $ms * 100 / $cores), $own
}
