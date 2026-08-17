<#
  nlprobe.ps1 - reconnaissance of the local 3DxNLServer endpoints.

  This is how every transport-layer claim in Onshape-3DxWare-Protocol.md was established.
  Re-run it after a 3DxWare update: it is entirely read-only, needs no hardware, and takes
  a couple of seconds.

  It reports:
    - which of the NLServer ports are bound, and by which process
    - the TLS certificate and its issuer, and whether that issuer is in a trust store
      (the trust anchor is the whole reason a browser will talk to a localhost server)
    - the /3dconnexion/nlproxy discovery response
    - whether Access-Control-Allow-Origin is allowlisted or merely reflected
    - which WebSocket sub-protocols are accepted

  Usage:
    .\nlprobe.ps1
    .\nlprobe.ps1 -Origin https://cad.onshape.com
#>
[CmdletBinding()]
param(
    [string]$NlHost = '127.51.68.120',
    [int[]]$Ports = @(8181, 8182),
    [string]$Origin = 'https://cad.onshape.com'
)

$ErrorActionPreference = 'Continue'

function Connect-Tls([string]$h, [int]$p) {
    $c = New-Object System.Net.Sockets.TcpClient
    $c.Connect($h, $p)
    $cb = { param($a,$b,$cc,$d) $true } -as [System.Net.Security.RemoteCertificateValidationCallback]
    $ssl = New-Object System.Net.Security.SslStream($c.GetStream(), $false, $cb)
    $ssl.AuthenticateAsClient($h)
    return @{ Client = $c; Ssl = $ssl }
}

function Send-Http($ssl, [string]$raw, [int]$timeoutMs = 3000) {
    $b = [Text.Encoding]::ASCII.GetBytes($raw)
    $ssl.Write($b, 0, $b.Length); $ssl.Flush()
    $ssl.ReadTimeout = $timeoutMs
    $buf = New-Object byte[] 8192
    $sb = New-Object Text.StringBuilder
    try {
        for ($i = 0; $i -lt 4; $i++) {
            $n = $ssl.Read($buf, 0, $buf.Length)
            if ($n -le 0) { break }
            [void]$sb.Append([Text.Encoding]::UTF8.GetString($buf, 0, $n))
            if ($sb.ToString() -match "`r`n`r`n") { break }
        }
    } catch { [void]$sb.Append("[read: " + $_.Exception.Message + "]") }
    return $sb.ToString()
}

Write-Host "== listeners ==" -ForegroundColor Cyan
$any = $false
Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue |
    Where-Object { $Ports -contains $_.LocalPort } |
    ForEach-Object {
        $any = $true
        $pn = (Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue).ProcessName
        Write-Host ("   {0}:{1}  pid {2} ({3})" -f $_.LocalAddress, $_.LocalPort, $_.OwningProcess, $pn)
    }
if (-not $any) { Write-Host '   none bound - is 3DxNLServer running?' -ForegroundColor Yellow }
Write-Host ''

Write-Host "== established sessions ==" -ForegroundColor Cyan
Get-NetTCPConnection -RemoteAddress $NlHost -ErrorAction SilentlyContinue |
    ForEach-Object {
        $pn = (Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue).ProcessName
        Write-Host ("   local {0} -> {1}  {2}  ({3})" -f $_.LocalPort, $_.RemotePort, $_.State, $pn)
    }
Write-Host ''

foreach ($p in $Ports) {
    Write-Host ("== port $p ==") -ForegroundColor Cyan
    $conn = $null
    try { $conn = Connect-Tls $NlHost $p } catch { Write-Host ("   connect failed: " + $_.Exception.Message) -ForegroundColor Yellow; Write-Host ''; continue }

    $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($conn.Ssl.RemoteCertificate)
    Write-Host ("   TLS      : " + $conn.Ssl.SslProtocol)
    Write-Host ("   subject  : " + $cert.Subject)
    Write-Host ("   issuer   : " + $cert.Issuer)
    Write-Host ("   validity : " + $cert.NotBefore.ToString('yyyy-MM-dd') + " .. " + $cert.NotAfter.ToString('yyyy-MM-dd'))
    Write-Host ("   sha1     : " + $cert.Thumbprint)
    foreach ($e in $cert.Extensions) {
        if ($e.Oid.FriendlyName -like '*Subject Alternative Name*') { Write-Host ("   SAN      : " + ($e.Format($false))) }
        if ($e.Oid.Value -eq '2.5.29.30') { Write-Host ("   NAME CONSTRAINTS: " + ($e.Format($false))) -ForegroundColor Green }
    }

    # discovery + CORS, on whichever port answers it
    $r = Send-Http $conn.Ssl ("GET /3dconnexion/nlproxy HTTP/1.1`r`nHost: ${NlHost}:$p`r`nOrigin: $Origin`r`nAccept: application/json; charset=utf-8`r`n`r`n")
    if ($r -match '200 OK') {
        Write-Host '   discovery:' -ForegroundColor Green
        foreach ($line in ($r -split "`r`n")) { if ($line.Trim()) { Write-Host ("      " + $line) } }
    }
    $conn.Ssl.Dispose(); $conn.Client.Close()

    # CORS: allowlisted, or reflected?
    try {
        $c2 = Connect-Tls $NlHost $p
        $r2 = Send-Http $c2.Ssl ("GET /3dconnexion/nlproxy HTTP/1.1`r`nHost: ${NlHost}:$p`r`nOrigin: https://probe.invalid`r`n`r`n")
        if ($r2 -match 'Access-Control-Allow-Origin:\s*(.+)') {
            $v = $Matches[1].Trim()
            if ($v -eq 'https://probe.invalid') {
                Write-Host '   CORS     : REFLECTED - any origin is accepted' -ForegroundColor Yellow
            } else {
                Write-Host ("   CORS     : allowlisted (" + $v + ")")
            }
        }
        $c2.Ssl.Dispose(); $c2.Client.Close()
    } catch { }

    # sub-protocol negotiation
    foreach ($proto in @('wamp', 'wamp.2.json', 'wamp.json', 'wamp.2.msgpack')) {
        try {
            $c3 = Connect-Tls $NlHost $p
            $key = [Convert]::ToBase64String((1..16 | ForEach-Object { Get-Random -Max 256 }))
            $req = "GET /3dconnexion/3dmouse HTTP/1.1`r`nHost: ${NlHost}:$p`r`nOrigin: $Origin`r`n" +
                   "Upgrade: websocket`r`nConnection: Upgrade`r`nSec-WebSocket-Key: $key`r`n" +
                   "Sec-WebSocket-Version: 13`r`nSec-WebSocket-Protocol: $proto`r`n`r`n"
            $r3 = Send-Http $c3.Ssl $req 2000
            $status = ($r3 -split "`r`n")[0]
            $neg = if ($r3 -match 'Sec-WebSocket-Protocol:\s*(.+)') { $Matches[1].Trim() } else { '-' }
            $col = if ($status -match '101') { 'Green' } else { 'DarkGray' }
            Write-Host ("   ws {0,-16} {1}   negotiated={2}" -f $proto, $status, $neg) -ForegroundColor $col
            $c3.Ssl.Dispose(); $c3.Client.Close()
        } catch { }
    }
    Write-Host ''
}

Write-Host '== trust anchors ==' -ForegroundColor Cyan
$found = $false
foreach ($store in 'Cert:\LocalMachine\Root','Cert:\CurrentUser\Root','Cert:\LocalMachine\CA','Cert:\CurrentUser\CA') {
    Get-ChildItem $store -ErrorAction SilentlyContinue |
        Where-Object { $_.Subject -like '*3Dconnexion*' } |
        ForEach-Object {
            $found = $true
            Write-Host ("   [" + $store + "]")
            Write-Host ("      " + $_.Subject)
            Write-Host ("      sha1 " + $_.Thumbprint + "   private key present: " + $_.HasPrivateKey)
        }
}
if (-not $found) { Write-Host '   no 3Dconnexion CA in any trust store' -ForegroundColor Yellow }
