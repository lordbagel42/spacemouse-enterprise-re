<#
  stop.ps1 - shut the panel down SAFELY and give the LCD back to 3DxWare.

  ALWAYS use this (or Esc / the window close button) rather than Stop-Process -Force.

  Why it matters: the display protocol is a 512-byte header declaring a payload length,
  followed by exactly that many payload bytes. If a writer is killed part-way through a
  payload, the device is left counting down bytes that never arrive, and it then treats
  the next session's header as pixel data. The panel shows permanent noise, and neither
  WinUsb_ResetPipe nor IOCTL_USB_HUB_CYCLE_PORT nor CM_Query_And_Remove_SubTree clears it
  (all three were tried). The only recoveries are:

      * unplug and replug the SpaceMouse, or
      * from an ELEVATED prompt:  pnputil /restart-device "<instance id>"

  Run .\recover.ps1 for the exact command for this machine.
#>
[CmdletBinding()]
param([switch]$KeepDriverStopped)

$svc = 'C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\3DxService.exe'

$procs = Get-Process -Name SmePanel, SmePong, SmeMirror, SmeShim -ErrorAction SilentlyContinue
if (-not $procs) {
    Write-Host 'nothing running.' -ForegroundColor Green
} else {
    foreach ($p in $procs) {
        Write-Host "closing $($p.ProcessName) (pid $($p.Id)) gracefully..." -ForegroundColor Yellow
        try { $null = $p.CloseMainWindow() } catch { }
    }
    # console tools (SmeMirror/SmePong/SmeShim) have no main window; they need Ctrl+C, so give
    # them a moment and only then fall back - a forced kill risks desyncing the panel.
    for ($i = 0; $i -lt 30; $i++) {
        Start-Sleep -Milliseconds 200
        if (-not (Get-Process -Id ($procs.Id) -ErrorAction SilentlyContinue)) { break }
    }
    $left = Get-Process -Id ($procs.Id) -ErrorAction SilentlyContinue
    if ($left) {
        Write-Warning "still running: $($left.ProcessName -join ', ')"
        Write-Warning 'Forcing them now WILL likely desync the display (see recover.ps1).'
        $left | Stop-Process -Force
    } else {
        Write-Host 'closed cleanly.' -ForegroundColor Green
    }
}

if (-not $KeepDriverStopped) {
    if (-not (Get-Process -Name 3DxService -ErrorAction SilentlyContinue)) {
        Write-Host 'starting 3DxService so it takes the LCD back...' -ForegroundColor Yellow
        if (Test-Path $svc) { Start-Process $svc } else { Write-Warning "not found: $svc" }
    } else {
        Write-Host '3DxService already running.' -ForegroundColor Green
    }
}
