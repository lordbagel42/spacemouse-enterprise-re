<#
  shim.ps1 - start SmeShim with the correct 3DxWare handover order.

  SmeShim does not replace 3DxWare, it restyles what 3DxWare puts on the LCD. 3DxService
  keeps handling motion, buttons, per-application profiles and application integration,
  and keeps writing LCDCfg.xml - its own live description of what it wants on the panel.
  SmeShim watches that file and draws the panel itself, in a theme of your choosing.

  The complication is that WinUSB access to the vendor interface is EXCLUSIVE, and a
  healthy 3DxService claims it for its own LCD rendering. Stopping 3DxService frees the
  interface but also stops the puck driving applications. So, exactly as panel.ps1 does:

      1. stop 3DxService
      2. start SmeShim, which claims the vendor interface
      3. start 3DxService again - it fails to get the LCD, but still does everything else

  Applications that were already running when 3DxService restarted may need restarting to
  reconnect. For browser-based CAD (Onshape) that means reloading the tab.

  Usage:
    .\shim.ps1                              # dark theme, 12 function keys
    .\shim.ps1 --theme=light
    .\shim.ps1 --theme=native               # their colours, for A/B comparison
    .\shim.ps1 --slots=all --cols=8         # every slot the device has
    .\shim.ps1 --brightness=40 --fps=20
    .\shim.ps1 -NoDriver                    # leave 3DxService stopped

  Stop it with Ctrl+C in its window, or .\stop.ps1. Never Stop-Process -Force while it is
  streaming: a half-written frame desyncs the panel until the device re-enumerates.
#>
[CmdletBinding()]
param(
    [switch]$NoDriver,
    [Parameter(ValueFromRemainingArguments = $true)] $ShimArgs
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe  = Join-Path $here 'SmeShim.exe'
$svc  = 'C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\3DxService.exe'

if (-not (Test-Path $exe)) { throw "SmeShim.exe not found. Run .\build.ps1 first." }
# Start-Process rejects an empty -ArgumentList outright ("argument is null, empty, or
# an element of the argument collection contains a null value"), so the no-argument
# case - the documented default - has to omit the parameter rather than pass @().
$ShimArgs = @($ShimArgs | Where-Object { $_ -ne $null -and "$_".Length -gt 0 })

# Any previous owner of the interface has to let go first, and it has to be a GRACEFUL
# exit: killing a writer mid-payload leaves the device counting down bytes that never
# arrive, and it then reads the next frame's header as pixel data.
$old = Get-Process -Name SmeShim, SmePanel, SmePong, SmeMirror -ErrorAction SilentlyContinue
if ($old) {
    foreach ($p in $old) { try { $null = $p.CloseMainWindow() } catch { } }
    Start-Sleep -Milliseconds 1200
    $left = $old | Where-Object { -not $_.HasExited }
    if ($left) {
        Write-Warning "still running: $($left.ProcessName -join ', '). Close them with Ctrl+C first."
        Write-Warning 'Forcing them now WILL likely desync the panel (see recover.ps1).'
    }
}

$hadDriver = [bool](Get-Process -Name 3DxService -ErrorAction SilentlyContinue)
if (-not $hadDriver) {
    Write-Warning '3DxService is not running. SmeShim reads the LCDCfg.xml that 3DxService'
    Write-Warning 'writes, so without it the panel will show the last state it can find.'
}

if ($hadDriver) {
    Write-Host '1/3 stopping 3DxService so it releases the LCD interface...' -ForegroundColor Yellow
    Stop-Process -Name 3DxService -Force
    Start-Sleep -Milliseconds 1500
}

Write-Host "2/3 starting SmeShim ($($ShimArgs -join ' '))..." -ForegroundColor Yellow
if ($ShimArgs.Count -gt 0) {
    $proc = Start-Process -FilePath $exe -ArgumentList $ShimArgs -PassThru
} else {
    $proc = Start-Process -FilePath $exe -PassThru
}
Start-Sleep -Seconds 3

if ($proc.HasExited) {
    Write-Warning "SmeShim exited immediately (code $($proc.ExitCode)) - it probably could not open the interface."
} else {
    Write-Host '    SmeShim is up and owns the LCD.' -ForegroundColor Green
}

if ($NoDriver) {
    Write-Host '3/3 skipped (-NoDriver): the puck will NOT control applications, and' -ForegroundColor Red
    Write-Host '    LCDCfg.xml will not be updated, so the panel will not follow app focus.' -ForegroundColor Red
} else {
    Write-Host '3/3 restarting 3DxService for motion / buttons / app integration...' -ForegroundColor Yellow
    if (Test-Path $svc) {
        Start-Process $svc
        Start-Sleep -Seconds 4
        if (Get-Process -Name 3DxService -ErrorAction SilentlyContinue) {
            Write-Host '    3DxService is up (without the LCD, which SmeShim now owns).' -ForegroundColor Green
        } else {
            Write-Warning '3DxService did not come back - the puck will not control apps.'
        }
    } else { Write-Warning "not found: $svc" }
}

# 3DxNLServer - the local WebSocket server that browser CAD connects to - crashes when
# 3DxService is stopped out from under it, about 20 s later, and restarting 3DxService does
# not bring it back. Onshape then stays disconnected through a full browser restart. So put
# it back if it went. (SpaceMouseDarkMode.exe does this automatically.)
$nl = 'C:\Program Files (x86)\3Dconnexion\3DxWare\3DxNLServer\bin\3DxNLServer.exe'
$nlWasUp = [bool](Get-Process -Name 3DxNLServer -ErrorAction SilentlyContinue)
if ($nlWasUp -or (Test-Path $nl)) {
    Write-Host 'watching 3DxNLServer for the post-handover crash...' -ForegroundColor Yellow
    $deadline = (Get-Date).AddSeconds(45)
    $restarted = $false
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 3
        if (-not (Get-Process -Name 3DxNLServer -ErrorAction SilentlyContinue)) {
            if (Test-Path $nl) {
                Start-Process -FilePath $nl -WorkingDirectory (Split-Path $nl)
                Write-Host '    3DxNLServer had crashed; restarted it (browser CAD works again).' -ForegroundColor Green
                $restarted = $true
            }
            break
        }
    }
    if (-not $restarted) { Write-Host '    3DxNLServer survived.' -ForegroundColor Green }
}

Write-Host ''
Write-Host 'NOTE: apps already open when 3DxService restarted may need to be restarted to' -ForegroundColor Cyan
Write-Host '      reconnect. For Onshape, reload the tab or restart the browser.' -ForegroundColor Cyan
Write-Host ''
Write-Host 'It can take up to ~80 s after an app switch for 3DxService to rewrite LCDCfg.xml.' -ForegroundColor Cyan
Write-Host 'Check what the shim is resolving with:  .\SmeShim.exe --dump-labels' -ForegroundColor Cyan
