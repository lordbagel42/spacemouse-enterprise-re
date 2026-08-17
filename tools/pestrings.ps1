<#
  pestrings.ps1 - a minimal `strings` for Windows binaries, with a regex filter.

  There is no strings.exe in the box and no Python on this machine, and pulling the
  procedure names out of 3DxNLServer.exe is what turned guesswork into fact - "3dx_rpc",
  "self:read", "self:update" and the com.3dconnexion.wamp.error.* URIs all came from here.
  Extracts both ASCII and UTF-16LE runs, since Windows binaries mix them freely.

  Usage:
    .\pestrings.ps1 -Path 'C:\Program Files (x86)\3Dconnexion\3DxWare\3DxNLServer\bin\3DxNLServer.exe'
    .\pestrings.ps1 -Path <exe> -Pattern '3dx_rpc|3dconnexion:|self:|wamp\.'
    .\pestrings.ps1 -Path <exe> -Pattern 'nlproxy' -Min 6
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Path,
    [string]$Pattern = '.',
    [int]$Min = 4
)

if (-not (Test-Path $Path)) { throw "not found: $Path" }
$bytes = [IO.File]::ReadAllBytes($Path)
$out = New-Object 'System.Collections.Generic.HashSet[string]'

# ASCII runs
$sb = New-Object Text.StringBuilder
foreach ($b in $bytes) {
    if ($b -ge 0x20 -and $b -lt 0x7f) { [void]$sb.Append([char]$b) }
    else { if ($sb.Length -ge $Min) { [void]$out.Add($sb.ToString()) }; [void]$sb.Clear() }
}
if ($sb.Length -ge $Min) { [void]$out.Add($sb.ToString()) }

# UTF-16LE runs: an ASCII byte followed by a zero high byte
$sb2 = New-Object Text.StringBuilder
for ($i = 0; $i -lt $bytes.Length - 1; $i += 2) {
    if ($bytes[$i + 1] -eq 0 -and $bytes[$i] -ge 0x20 -and $bytes[$i] -lt 0x7f) { [void]$sb2.Append([char]$bytes[$i]) }
    else { if ($sb2.Length -ge $Min) { [void]$out.Add($sb2.ToString()) }; [void]$sb2.Clear() }
}
if ($sb2.Length -ge $Min) { [void]$out.Add($sb2.ToString()) }

$out | Where-Object { $_ -match $Pattern } | Sort-Object
