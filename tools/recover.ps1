<#
  recover.ps1 - fix a desynced LCD (permanent garbled pixels).

  Cause: a writer was killed part-way through a payload, so the device is still counting
  down bytes from the previous header and now reads every subsequent header as pixel data.

  What does NOT work (all tested on this hardware):
    * WinUsb_AbortPipe / ResetPipe / FlushPipe        - clears the host side only
    * sending throwaway black frames                  - cannot re-align a byte stream
    * IOCTL_USB_HUB_CYCLE_PORT                        - err 31, unsupported on this xHCI
    * CM_Query_And_Remove_SubTree + Reenumerate       - CR 51, vetoed without admin

  What does work: making the device re-enumerate.
#>
$id = (Get-PnpDevice -PresentOnly -ErrorAction SilentlyContinue |
        Where-Object { $_.InstanceId -like 'USB\VID_256F&PID_C633\*' } |
        Select-Object -First 1).InstanceId

Write-Host ''
Write-Host 'To recover the display, either:' -ForegroundColor Cyan
Write-Host ''
Write-Host '  1. Unplug the SpaceMouse and plug it back in   (no admin needed)' -ForegroundColor White
Write-Host ''
if ($id) {
    Write-Host '  2. Or run this from an ELEVATED PowerShell:' -ForegroundColor White
    Write-Host ''
    Write-Host "       pnputil /restart-device `"$id`"" -ForegroundColor Yellow
    Write-Host ''
} else {
    Write-Warning 'SpaceMouse Enterprise not found - is it connected?'
}
Write-Host 'Then verify with:  .\SmeDisplay.exe bars' -ForegroundColor Cyan
Write-Host ''
Write-Host 'To avoid this: stop the panel with .\stop.ps1, Esc, or the window close' -ForegroundColor Cyan
Write-Host 'button. Never Stop-Process -Force it while it is streaming.' -ForegroundColor Cyan
