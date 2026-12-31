$exe = "$PSScriptRoot\..\target\release\examples\frame.exe"; $cores = [Environment]::ProcessorCount
function Dwm { $p = Get-CimInstance Win32_Process -Filter "Name='dwm.exe'"; ($p | ForEach-Object { $_.KernelModeTime + $_.UserModeTime } | Measure-Object -Sum).Sum / 1e4 }
foreach ($m in 'nothing','--bare','--rest','--hold','--auto') {
  $out = "$env:TEMP\zerolestia-frame-cost.txt"; $d0 = Dwm; $t = [Diagnostics.Stopwatch]::StartNew(); $gpu = @()
  if ($m -ne 'nothing') { $p = Start-Process $exe -ArgumentList "$m --seconds 7" -PassThru -NoNewWindow -RedirectStandardOutput $out }
  while ($t.ElapsedMilliseconds -lt 6500) { $gpu += [int](nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits); Start-Sleep -Milliseconds 700 }
  $d1 = Dwm; $s = $t.Elapsed.TotalSeconds
  if ($m -ne 'nothing') { $p.WaitForExit(); $line = (Get-Content $out) } else { $line = 'nothing: (the desktop alone)' }
  '{0}  || dwm {1:N2} % of the PC | GPU {2:N0} %' -f $line, (($d1 - $d0) / ($s * 1000) * 100 / $cores), ($gpu | Measure-Object -Average).Average
}
