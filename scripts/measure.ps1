param([string]$Exe = "$PSScriptRoot\..\src-tauri\target\release\treaddock.exe",[int]$Seconds=60,[int]$Runs=3,[switch]$Minimized,[switch]$Fixture)
$ErrorActionPreference = 'Stop'
function Measure-TreadTree([int]$rootId) {
 $rows = Get-CimInstance Win32_Process -Filter "Name='treaddock.exe' OR Name='msedgewebview2.exe'"
 $ids = @($rootId)
 do {
   $before=$ids.Count
   foreach ($p in $rows) {
     if ($ids -contains $p.ParentProcessId -and $ids -notcontains $p.ProcessId) { $ids += $p.ProcessId }
   }
 } while ($before -ne $ids.Count)
 $procs=Get-Process -Id $ids -ErrorAction SilentlyContinue
 [pscustomobject]@{count=$procs.Count;ws=[math]::Round(($procs.WorkingSet64|Measure-Object -Sum).Sum/1MB,2);privateMB=[math]::Round(($procs.PrivateMemorySize64|Measure-Object -Sum).Sum/1MB,2);cpu=($procs.CPU|Measure-Object -Sum).Sum}
}
if(Get-Process treaddock -ErrorAction SilentlyContinue){throw 'Close TreadDock before profiling'}
foreach($run in 1..$Runs){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 $params=@('--benchmark')
 if($Fixture -and $run -eq $Runs){$params+='--fixture'}
 if($Minimized){$params+='--minimized'}
 $p=Start-Process -FilePath $Exe -ArgumentList $params -PassThru
 $marker=Join-Path $env:TEMP "treaddock-$($p.Id).tti"
 while(!(Test-Path -LiteralPath $marker)){
  if($timer.Elapsed.TotalSeconds -gt 20 -or $p.HasExited){throw "No interactive marker for $($p.Id)"}
  Start-Sleep -Milliseconds 10
 }
 $ms=[math]::Round(((Get-Item -LiteralPath $marker).LastWriteTimeUtc-$p.StartTime.ToUniversalTime()).TotalMilliseconds)
 Remove-Item -LiteralPath $marker
 Write-Output "Run $run TTI $ms ms"
 if($run -eq $Runs){
  if($Fixture){
    $finish=Join-Path $env:TEMP "treaddock-$($p.Id).fixture"
    Start-Sleep -Milliseconds 2300
    $prev=Measure-TreadTree $p.Id
    $sample=[Diagnostics.Stopwatch]::StartNew()
    $ws=0
    $peak=0
    $priv=0
    while(!(Test-Path -LiteralPath $finish)){
      if($timer.Elapsed.TotalSeconds -gt 40){throw "Missing offline fixture result"}
      Start-Sleep -Milliseconds 120
      $current=Measure-TreadTree $p.Id
      $peak=[math]::Max([double]$peak,100*($current.cpu-$prev.cpu)/($sample.Elapsed.TotalSeconds*[Environment]::ProcessorCount))
      $sample.Restart()
      $prev=$current
      $ws=[math]::Max([double]$ws,[double]$current.ws)
      $priv=[math]::Max([double]$priv,[double]$current.privateMB)
    }
    Get-Content -LiteralPath $finish
    Remove-Item -LiteralPath $finish
    Write-Output "Sampled fixture peak WS $ws private $priv CPU $peak %"
  }
  Start-Sleep -Seconds 8
  $a=Measure-TreadTree $p.Id
  $timer.Restart()
  Start-Sleep -Seconds $Seconds
  $b=Measure-TreadTree $p.Id
  $percent=100*($b.cpu-$a.cpu)/($timer.Elapsed.TotalSeconds*[Environment]::ProcessorCount)
  Write-Output "$a -> $b CPU $percent %"
 }
 [void]$p.CloseMainWindow()
 if(!$p.WaitForExit(6000)){throw "Close failed"}
 Start-Sleep -Seconds 2
}

