<#
  mirror.ps1 - run SmeMirror with 3DxService safely out of the way.

  3DxService holds the SpaceMouse Enterprise vendor interface exclusively (so our
  CreateFile fails with ACCESS_DENIED) and also repaints its own button labels over
  whatever we draw. This stops it for the duration and restarts it afterwards, even
  if the mirror crashes or you Ctrl+C.

  Examples:
    .\mirror.ps1 --cursor --cursor-overlay
    .\mirror.ps1 --window=Notepad --fit=width
    .\mirror.ps1 --region=0,0,1920,450 --fit=stretch
    .\mirror.ps1 --foreground --brightness=60
#>
[CmdletBinding()]
param([Parameter(ValueFromRemainingArguments = $true)] $MirrorArgs)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe  = Join-Path $here 'SmeMirror.exe'
$svc  = 'C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\3DxService.exe'

if (-not (Test-Path $exe)) { throw "SmeMirror.exe not found next to this script. Run build.ps1 first." }

$wasRunning = [bool](Get-Process -Name 3DxService -ErrorAction SilentlyContinue)
if ($wasRunning) {
    Write-Host 'stopping 3DxService (will be restarted on exit)...' -ForegroundColor Yellow
    Stop-Process -Name 3DxService -Force
    Start-Sleep -Milliseconds 1200
}

try {
    & $exe @MirrorArgs
}
finally {
    if ($wasRunning) {
        Write-Host 'restarting 3DxService...' -ForegroundColor Yellow
        if (Test-Path $svc) { Start-Process $svc } else { Write-Warning "not found: $svc" }
    }
}
