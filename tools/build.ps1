<#
  build.ps1 - compile the SpaceMouse Enterprise tools with the .NET Framework compiler.

  Uses csc.exe from the in-box .NET Framework, so nothing needs installing.
  Note that this is an old compiler (C# 5 era): no `out var`, no `??`, no ternary
  with null-conditional. Keep the sources plain.
#>
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$csc  = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path $csc)) { throw "csc.exe not found at $csc" }

function Build($outName, $sources, $extra) {
    $out = Join-Path $here $outName
    # @(...) matters: a single-element pipeline result is a scalar string, and splatting
    # a string passes it one character at a time.
    $src   = @($sources | ForEach-Object { Join-Path $here $_ })
    $flags = @($extra)
    Write-Host "building $outName ..." -NoNewline
    & $csc /nologo /unsafe /optimize+ "/out:$out" @flags @src
    if ($LASTEXITCODE -ne 0) { Write-Host ' FAILED' -ForegroundColor Red; throw "build failed: $outName" }
    Write-Host ' ok' -ForegroundColor Green
}

# live desktop mirror (several Main()s in the source set, so pick the entry point)
Build 'SmeMirror.exe' @('SmeMirror.cs','SmeStream.cs','SmeWidget.cs','SmeDisplay.cs','SmeToolLib.cs','DeflateFixed.cs') `
      @('/main:MirrorMain','/r:System.Drawing.dll')

# draggable always-on-top 640x150 viewport frame
Build 'SmePanel.exe' @('SmePanel.cs','SmeStream.cs','SmeWidget.cs','SmeDisplay.cs','SmeToolLib.cs','DeflateFixed.cs') `
      @('/target:winexe','/main:PanelProgram','/r:System.Drawing.dll','/r:System.Windows.Forms.dll')

# Pong on the panel, paddle driven by the puck
Build 'SmePong.exe' @('SmePong.cs','SmeStream.cs','SmeDisplay.cs','SmeToolLib.cs','DeflateFixed.cs') `
      @('/main:PongMain','/r:System.Drawing.dll')

# dark-mode shim: re-renders the native 3Dconnexion LCD content from LCDCfg.xml.
# SmePong.cs comes along for PuckReader (live press highlighting).
Build 'SmeShim.exe' @('SmeShim.cs','SmePong.cs','SmeStream.cs','SmeDisplay.cs','SmeToolLib.cs','DeflateFixed.cs') `
      @('/main:ShimMain','/r:System.Drawing.dll','/r:System.Xml.dll')

# the shim as a double-clickable tray application: does the 3DxService handover itself and
# guarantees the shim is asked to stop rather than killed. winexe, so no console window.
Build 'SpaceMouseDarkMode.exe' @('SmeApp.cs') `
      @('/target:winexe','/main:AppMain','/r:System.Drawing.dll','/r:System.Windows.Forms.dll')

# still images, colour bars, GIF playback, throughput benchmark
Build 'SmeDisplay.exe' @('SmeDisplay.cs','SmeToolLib.cs','DeflateFixed.cs') `
      @('/main:DisplayMain','/r:System.Drawing.dll')

# HID enumeration, live report capture, feature/output report access
Build 'HidInfo.exe' @('HidInfo.cs') @()

# unfiltered USB descriptors straight from the parent hub
Build 'HubDesc.exe' @('HubDesc.cs') @()

# motion report cadence - the baseline for "is the jitter the device or the client"
Build 'SmeMotion.exe' @('SmeMotion.cs','SmeToolLib.cs','SmeDisplay.cs','DeflateFixed.cs') `
      @('/main:MotionProbe','/r:System.Drawing.dll')

# offline encoder benchmark (no USB) - payload size is what limits frame rate
Build 'SmeBench.exe' @('SmeBench.cs','SmeWidget.cs','SmeDisplay.cs','SmeToolLib.cs','DeflateFixed.cs') `
      @('/main:BenchMain','/r:System.Drawing.dll')

Write-Host "`ndone. try:  .\mirror.ps1 --cursor --cursor-overlay" -ForegroundColor Cyan
