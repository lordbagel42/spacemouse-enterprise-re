<#
  nlclient.ps1 - emulate the Onshape browser client against 3DxNLServer.

  Speaks the same WAMP v1 exchange that Onshape's bundled 3DconnexionJS does: discovery,
  connect with sub-protocol "wamp", declare the CURIE prefixes, create a 3dmouse and then
  a 3dcontroller, subscribe to the controller topic, take focus, and answer the driver's
  tunnelled self:read / self:update calls. See Onshape-3DxWare-Protocol.md section 3.

  This is a protocol probe, not a driver. It answers self:read with a fixed identity
  camera, so nothing it does moves anything - the point is to prove the exchange and to
  watch what the driver sends unprompted.

  NOTE ON FOCUS: the driver delivers motion to whichever client holds focus. A real
  Onshape tab will win. To see motion here, close the Onshape tabs first.

  WARNING: 3DxNLServer crashes when 3DxService is stopped out from under it, ~20 s later,
  and does not come back when the service restarts - so anything that does the LCD handover
  kills browser CAD until NLServer is started again. That is the usual reason Onshape stops
  connecting; it is not caused by this script. Recovery either way:

      Start-Process 'C:\Program Files (x86)\3Dconnexion\3DxWare\3DxNLServer\bin\3DxNLServer.exe'

  then reload the CAD tab. See section 2.4 of Onshape-3DxWare-Protocol.md.

  Usage:
    .\nlclient.ps1                 # 30 s session, log everything
    .\nlclient.ps1 -Seconds 120
    .\nlclient.ps1 -Quiet          # only the interesting frames
#>
[CmdletBinding()]
param(
    [int]$Seconds = 30,
    [string]$NlHost = '127.51.68.120',
    [int]$Port = 0,                      # 0 = ask the discovery endpoint
    [string]$PageUrl = 'https://cad.onshape.com/documents/probe/w/probe/e/probe',
    [switch]$Quiet
)

[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12

# ---------------------------------------------------------------- discovery
if ($Port -eq 0) {
    $Port = 8182
    try {
        $d = Invoke-RestMethod -Uri "https://${NlHost}:8181/3dconnexion/nlproxy" `
                               -Headers @{ Accept = 'application/json; charset=utf-8' } -TimeoutSec 4
        $Port = $d.port
        Write-Host ("discovery: port=" + $d.port + " version=" + $d.version) -ForegroundColor Cyan
    } catch {
        # 8181 is not always bound; the port it hands out is stable in practice
        Write-Host "discovery port 8181 unreachable - falling back to $Port" -ForegroundColor Yellow
    }
}

$ws = New-Object System.Net.WebSockets.ClientWebSocket
$ws.Options.AddSubProtocol('wamp')                 # WAMP v1 - NOT wamp.2.json
try { $ws.Options.SetRequestHeader('Origin', 'https://cad.onshape.com') } catch { }
$ct = [Threading.CancellationToken]::None
try { $null = $ws.ConnectAsync([Uri]"wss://${NlHost}:$Port/3dconnexion/3dmouse", $ct).GetAwaiter().GetResult() }
catch { Write-Error ("connect failed: " + $_.Exception.GetBaseException().Message); exit 1 }
Write-Host ("connected, sub-protocol='" + $ws.SubProtocol + "'") -ForegroundColor Green

function Send-Str([string]$json, [switch]$Chatty) {
    if (-not $Quiet -or $Chatty) { Write-Host ">>> $json" -ForegroundColor DarkGray }
    $b = [Text.Encoding]::UTF8.GetBytes($json)
    $seg = New-Object System.ArraySegment[byte] (,$b)
    $null = $ws.SendAsync($seg, [System.Net.WebSockets.WebSocketMessageType]::Text, $true, $ct).GetAwaiter().GetResult()
}

$buf = New-Object byte[] 262144
$seg = New-Object System.ArraySegment[byte] (,$buf)
function Recv([int]$ms) {
    if ($ws.State -ne 'Open') { return $null }
    $t = $ws.ReceiveAsync($seg, $ct)
    try { if (-not $t.Wait($ms)) { return $null } } catch { return $null }
    $r = $t.Result
    if ($r.MessageType -eq 'Close') { return $null }
    return [Text.Encoding]::UTF8.GetString($buf, 0, $r.Count)
}

Write-Host ("<<< " + (Recv 4000))            # WELCOME [0, sessionId, 1, ident]

# CURIE prefixes. "self" is the page's own URL - it namespaces the driver's callbacks.
Send-Str ('[1,"3dx_rpc","wss://' + $NlHost + '/3dconnexion#"]')
Send-Str ('[1,"3dconnexion","wss://' + $NlHost + '/3dconnexion"]')
Send-Str ('[1,"self","' + $PageUrl + '"]')

# create 3dmouse -> {connexion:"<string>"};  version is a BARE STRING, positionally
Send-Str '[2,"c1","3dx_rpc:create","3dconnexion:3dmouse","1.0"]'
$connexion = $null
$dl = (Get-Date).AddSeconds(6)
while ((Get-Date) -lt $dl -and -not $connexion) {
    $m = Recv 1500; if (-not $m) { continue }
    Write-Host "<<< $m"
    if ($m -match '"connexion"\s*:\s*"([^"]+)"') { $connexion = $Matches[1] }
}
if (-not $connexion) { Write-Error 'no connexion returned'; $ws.Dispose(); exit 1 }
Write-Host ("== connexion = $connexion") -ForegroundColor Green

# create 3dcontroller -> {instance:<integer>}.  connexion is a string, instance is not.
Send-Str ('[2,"c2","3dx_rpc:create","3dconnexion:3dcontroller","' + $connexion +
          '",{"version":1.0,"name":"nlclient probe","rowMajorOrder":false}]')
$instance = $null
$dl = (Get-Date).AddSeconds(6)
while ((Get-Date) -lt $dl -and -not $instance) {
    $m = Recv 1500; if (-not $m) { continue }
    Write-Host "<<< $m"
    if ($m -match '"instance"\s*:\s*"?([0-9A-Za-z_-]+)"?') { $instance = $Matches[1] }
}
if (-not $instance) { Write-Error 'no instance returned'; $ws.Dispose(); exit 1 }
Write-Host ("== instance = $instance") -ForegroundColor Green

Send-Str ('[5,"3dconnexion:3dcontroller/' + $instance + '"]')
Send-Str ('[2,"c3","3dx_rpc:update","3dconnexion:3dcontroller/' + $instance + '",{"focus":true}]')

# What we claim to be when the driver asks. Identity camera, unit model.
$I4 = '[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]'
$answers = @{
    'view.affine' = $I4; 'view.extents' = '[-1,-1,-1,1,1,1]'; 'view.perspective' = 'false'
    'view.target' = '[0,0,0]'; 'view.rotatable' = 'true'; 'view.fov' = '0.7'
    'model.extents' = '[-1,-1,-1,1,1,1]'; 'pivot.position' = '[0,0,0]'
    'selection.empty' = 'true'; 'coordinateSystem' = $I4; 'views.front' = $I4
    'pointer.position' = '[0,0,0]'; 'hit.lookat' = '[0,0,0]'
}

Write-Host ("--- steady state for $Seconds s ---") -ForegroundColor Cyan
$seen = @{}
$end = (Get-Date).AddSeconds($Seconds)
try {
while ((Get-Date) -lt $end -and $ws.State -eq 'Open') {
    $m = Recv 1000
    if (-not $m) { continue }
    if (-not $Quiet) {
        $s = $m; if ($s.Length -gt 400) { $s = $s.Substring(0, 400) + '...' }
        Write-Host "<<< $s"
    }
    if ($m -notmatch '^\[8,') { continue }
    try { $ev = ConvertFrom-Json $m } catch { continue }
    $inner = $ev[2]
    if (-not $inner -or $inner[0] -ne 2) { continue }
    $callId = $inner[1]; $proc = [string]$inner[2]; $prop = [string]$inner[4]

    if (-not $seen.ContainsKey("$proc $prop")) {
        $seen["$proc $prop"] = 0
        Write-Host ("    first: $proc $prop") -ForegroundColor Magenta
    }
    $seen["$proc $prop"]++

    if ($proc -like '*read*') {
        $v = $answers[$prop]
        if ($null -eq $v) { $v = 'null' }        # never CALLERROR for an unknown property
        Send-Str ('[3,"' + $callId + '",' + $v + ']')
    } elseif ($proc -like '*update*') {
        Send-Str ('[3,"' + $callId + '",true]')
    } else {
        Send-Str ('[4,"' + $callId + '","' + $proc + '#generic","unknown procedure"]')
    }
}

}
finally {
    # Always tear the objects down. Abandoning a session that still owns a 3dmouse and a
    # 3dcontroller is the most likely way to crash 3DxNLServer - see the warning above -
    # so this runs on Ctrl+C and on error too, not just on the happy path.
    if ($ws.State -eq 'Open' -and $connexion) {
        try { Send-Str ('[2,"c9","3dx_rpc:delete","3dconnexion:3dmouse/' + $connexion + '"]') -Chatty } catch { }
        Start-Sleep -Milliseconds 400
        try { $ws.CloseAsync([System.Net.WebSockets.WebSocketCloseStatus]::NormalClosure, 'bye',
                             [Threading.CancellationToken]::None).Wait(2000) | Out-Null } catch { }
    }
    try { $ws.Dispose() } catch { }
}

Write-Host ''
Write-Host '== properties exercised ==' -ForegroundColor Cyan
$seen.GetEnumerator() | Sort-Object Name | ForEach-Object { Write-Host ("   {0,-40} {1}" -f $_.Key, $_.Value) }
