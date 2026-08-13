<#
  panel.ps1 - start SmePanel with the correct handover order.

  WinUSB access to the SpaceMouse's vendor interface is EXCLUSIVE. A healthy 3DxService
  claims it for its own LCD rendering, so SmePanel cannot open it while 3DxService is up.
  But stopping 3DxService also stops the puck driving applications, because 3DxWare is
  what feeds motion to apps (Onshape, Fusion, the Trainer, ...).

  The order that gives you both:
      1. stop 3DxService
      2. start SmePanel, which claims the vendor interface
      3. start 3DxService again - it fails to get the LCD, but still handles motion,
         buttons and app integration

  Applications that were already running when 3DxService restarted may need restarting
  themselves to reconnect. For browser-based CAD (Onshape) that means reloading the tab
  or restarting the browser.

  Usage:
    .\panel.ps1                                  # defaults: 30 fps, posterize 3
    .\panel.ps1 --fps=20 --scale=0.5
    .\panel.ps1 --dock=Notepad --fit=letterbox
    .\panel.ps1 -NoDriver                        # leave 3DxService stopped
#>
[CmdletBinding()]
param(
    [switch]$NoDriver,
    [Parameter(ValueFromRemainingArguments = $true)] $PanelArgs
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe  = Join-Path $here 'SmePanel.exe'
$svc  = 'C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\3DxService.exe'

if (-not (Test-Path $exe)) { throw "SmePanel.exe not found. Run .\build.ps1 first." }
if (-not $PanelArgs -or $PanelArgs.Count -eq 0) {
    $PanelArgs = @('--fps=30', '--posterize=3', '--brightness=75')
}

# Any previous instance must let go of the interface first. Close it GRACEFULLY: killing
# a writer mid-payload leaves the device counting down the declared length, so the next
# session's header gets eaten as pixel data and the panel shows garbage.
$old = Get-Process -Name SmePanel, SmePong -ErrorAction SilentlyContinue
if ($old) {
    foreach ($p in $old) { try { $null = $p.CloseMainWindow() } catch { } }
    Start-Sleep -Milliseconds 1200
    $old | Where-Object { -not $_.HasExited } | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 400
}

$hadDriver = [bool](Get-Process -Name 3DxService -ErrorAction SilentlyContinue)
if ($hadDriver) {
    Write-Host '1/3 stopping 3DxService so it releases the LCD interface...' -ForegroundColor Yellow
    Stop-Process -Name 3DxService -Force
    Start-Sleep -Milliseconds 1500
}

Write-Host "2/3 starting SmePanel ($($PanelArgs -join ' '))..." -ForegroundColor Yellow
Start-Process -FilePath $exe -ArgumentList $PanelArgs
Start-Sleep -Seconds 3

if (-not (Get-Process -Name SmePanel -ErrorAction SilentlyContinue)) {
    Write-Warning 'SmePanel exited immediately - it probably could not open the interface.'
} else {
    Write-Host '    SmePanel is up and owns the LCD.' -ForegroundColor Green
}

if ($NoDriver) {
    Write-Host '3/3 skipped (-NoDriver): the puck will NOT control applications.' -ForegroundColor Red
} else {
    Write-Host '3/3 restarting 3DxService for motion / buttons / app integration...' -ForegroundColor Yellow
    if (Test-Path $svc) {
        Start-Process $svc
        Start-Sleep -Seconds 4
        if (Get-Process -Name 3DxService -ErrorAction SilentlyContinue) {
            Write-Host '    3DxService is up (without the LCD, which SmePanel now owns).' -ForegroundColor Green
        } else {
            Write-Warning '3DxService did not come back - the puck will not control apps.'
        }
    } else { Write-Warning "not found: $svc" }
}

Write-Host ''
Write-Host 'NOTE: apps already open when 3DxService restarted may need to be restarted to' -ForegroundColor Cyan
Write-Host '      reconnect. For Onshape, reload the tab or restart the browser.' -ForegroundColor Cyan
