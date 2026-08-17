<#
  dump-icons.ps1 - collect every icon 3DxWare uses for the SpaceMouse into one tree.

  There are three distinct sources and they are easy to confuse, so the output keeps
  them apart:

    driver-glyphs/   Loose image files shipped with the driver. These are what the LCD
                     and the settings UI draw for driver-internal actions - Fit, Undo,
                     the keyboard-modifier keys, the radial-menu marker.

    profile-embedded/  Icons carried *inside* the application profiles as base64 in
                     <ButtonAction><Image><Data>. Every supported CAD application has
                     its own set - this is the bulk of them, and it is where per-command
                     artwork like "Revolve" or "Fastened mate" lives.

    app-pushed/      Icons an application sent to the driver at runtime over the navlib
                     "S80" transport, cached under Cfg\Ext\*.images.xml and keyed by the
                     application's own command IDs. Onshape's whole toolbar arrives this
                     way, as SVG. These files are per-session and disappear, so this is
                     the only source that is not reproducible from an install alone.

  Formats are detected from magic bytes rather than trusted from the XML: the embedded
  payloads are variously PNG, SVG and ICO regardless of what the surrounding element is
  called.

  Usage:
    .\dump-icons.ps1                       # -> harvest\icons
    .\dump-icons.ps1 -Out D:\somewhere
#>
[CmdletBinding()]
param(
    [string]$Out
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $Out) { $Out = Join-Path (Split-Path -Parent $here) 'harvest\icons' }

$core    = 'C:\Program Files\3Dconnexion\3DxWare\3DxWinCore'
$coreCfg = Join-Path $core 'Cfg'
$userCfg = @("$env:APPDATA\3Dconnexion\3DxWare\Cfg", "$env:LOCALAPPDATA\3Dconnexion\3DxWare\Cfg")
$extDirs = @("$env:LOCALAPPDATA\3Dconnexion\3DxWare\Cfg\Ext", "$env:APPDATA\3Dconnexion\3DxWare\Cfg\Ext")

$index = New-Object System.Collections.Generic.List[object]

function Ext-For([byte[]]$b) {
    if ($b.Length -ge 8 -and $b[0] -eq 0x89 -and $b[1] -eq 0x50 -and $b[2] -eq 0x4E -and $b[3] -eq 0x47) { return '.png' }
    if ($b.Length -ge 3 -and $b[0] -eq 0xFF -and $b[1] -eq 0xD8 -and $b[2] -eq 0xFF) { return '.jpg' }
    if ($b.Length -ge 4 -and $b[0] -eq 0x00 -and $b[1] -eq 0x00 -and $b[2] -eq 0x01 -and $b[3] -eq 0x00) { return '.ico' }
    if ($b.Length -ge 6 -and $b[0] -eq 0x47 -and $b[1] -eq 0x49 -and $b[2] -eq 0x46) { return '.gif' }
    if ($b.Length -ge 2 -and $b[0] -eq 0x42 -and $b[1] -eq 0x4D) { return '.bmp' }
    # SVG and other XML arrive as text, possibly with a BOM or leading whitespace
    $head = [Text.Encoding]::UTF8.GetString($b, 0, [Math]::Min(600, $b.Length))
    if ($head -match '<svg|<\?xml') { return '.svg' }
    return '.bin'
}

function Safe([string]$s) {
    if ($null -eq $s) { return 'unnamed' }
    $t = $s -replace '[\\/:*?"<>|]', '_'
    $t = $t.Trim()
    if ($t.Length -eq 0) { return 'unnamed' }
    if ($t.Length -gt 120) { $t = $t.Substring(0, 120) }
    return $t
}

function Write-Payload($dir, $baseName, [byte[]]$bytes, $source, $origin, $actionId, $note) {
    $null = New-Item -ItemType Directory -Force $dir
    $ext = Ext-For $bytes
    $path = Join-Path $dir ((Safe $baseName) + $ext)
    $n = 1
    while (Test-Path $path) { $path = Join-Path $dir ((Safe $baseName) + "~$n" + $ext); $n++ }
    [IO.File]::WriteAllBytes($path, $bytes)
    $index.Add([pscustomobject]@{
        Source   = $source
        Origin   = $origin
        ActionID = $actionId
        Format   = $ext.TrimStart('.')
        Bytes    = $bytes.Length
        File     = $path.Substring($Out.Length).TrimStart('\')
        Note     = $note
    })
}

Write-Host "output: $Out" -ForegroundColor Cyan
$null = New-Item -ItemType Directory -Force $Out

# ---------------------------------------------------------------- 1. loose files
Write-Host '1/3  driver glyph files...' -ForegroundColor Yellow
$glyphDirs = @(
    (Join-Path $coreCfg 'images\3DxService'),
    (Join-Path $core 'images'),
    (Join-Path $core 'Icons')
) | Where-Object { Test-Path $_ }

foreach ($gd in $glyphDirs) {
    $label = Split-Path $gd -Leaf
    if ($label -ieq 'images' -or $label -ieq 'Icons') { $label = (Split-Path (Split-Path $gd -Parent) -Leaf) + '-' + $label }
    $dest = Join-Path $Out "driver-glyphs\$label"
    $null = New-Item -ItemType Directory -Force $dest
    foreach ($f in Get-ChildItem $gd -File -Recurse) {
        Copy-Item $f.FullName (Join-Path $dest $f.Name) -Force
        $index.Add([pscustomobject]@{
            Source = 'driver-glyphs'; Origin = $gd; ActionID = [IO.Path]::GetFileNameWithoutExtension($f.Name)
            Format = $f.Extension.TrimStart('.'); Bytes = $f.Length
            File = "driver-glyphs\$label\$($f.Name)"; Note = ''
        })
    }
    Write-Host ("     " + $gd + "  -> " + (Get-ChildItem $dest -File).Count + " files")
}

# ------------------------------------------------- 2. base64 embedded in profiles
Write-Host '2/3  icons embedded in application profiles...' -ForegroundColor Yellow
$cfgDirs = @($coreCfg) + ($userCfg | Where-Object { Test-Path $_ })
$profCount = 0; $embCount = 0
foreach ($cd in $cfgDirs) {
    foreach ($xml in Get-ChildItem $cd -Filter *.xml -File -ErrorAction SilentlyContinue) {
        $text = [IO.File]::ReadAllText($xml.FullName)
        if ($text -notmatch '<ButtonAction') { continue }
        try { $doc = New-Object System.Xml.XmlDocument; $doc.PreserveWhitespace = $false; $doc.LoadXml($text) }
        catch { Write-Host ("     skip (unparsable): " + $xml.Name) -ForegroundColor DarkGray; continue }
        $nodes = $doc.GetElementsByTagName('ButtonAction')
        if ($nodes.Count -eq 0) { continue }
        $profileName = [IO.Path]::GetFileNameWithoutExtension($xml.Name)
        $wrote = 0
        foreach ($ba in $nodes) {
            $id = $null; $nm = $null; $data = $null
            foreach ($c in $ba.ChildNodes) {
                switch -Regex ($c.Name) {
                    '^ID$'    { $id = $c.InnerText }
                    '^Name$'  { $nm = $c.InnerText }
                    '^Image$' { $d = $c.SelectSingleNode('Data'); if ($d) { $data = $d.InnerText } }
                }
            }
            if (-not $data) { continue }
            $clean = ($data -replace '\s', '')
            if ($clean.Length -lt 16) { continue }
            try { $bytes = [Convert]::FromBase64String($clean) } catch { continue }
            $base = if ($id) { $id } else { $nm }
            Write-Payload (Join-Path $Out "profile-embedded\$profileName") $base $bytes 'profile-embedded' $xml.FullName $id $nm
            $wrote++; $embCount++
        }
        if ($wrote -gt 0) { $profCount++; Write-Host ("     " + $xml.Name.PadRight(34) + " $wrote") }
    }
}
Write-Host ("     $embCount icons from $profCount profiles")

# ------------------------------------------------------ 3. runtime app-pushed set
Write-Host '3/3  icons pushed by running applications (Cfg\Ext)...' -ForegroundColor Yellow
$pushed = 0
foreach ($ed in $extDirs | Where-Object { Test-Path $_ }) {
    foreach ($xml in Get-ChildItem $ed -Filter '*images.xml' -File -ErrorAction SilentlyContinue) {
        try { $doc = New-Object System.Xml.XmlDocument; $doc.Load($xml.FullName) } catch { continue }
        $exe = 'unknown'; $sync = ''
        $ai = $doc.GetElementsByTagName('AppInfo')
        if ($ai.Count -gt 0) {
            $e = $ai[0].SelectSingleNode('ExecutableName'); if ($e) { $exe = [IO.Path]::GetFileNameWithoutExtension($e.InnerText) }
            $s = $ai[0].SelectSingleNode('SyncID');         if ($s) { $sync = $s.InnerText }
        }
        $dir = Join-Path $Out ("app-pushed\" + (Safe ($exe + '-' + $sync)))
        $n = 0
        foreach ($ai2 in $doc.GetElementsByTagName('AppImage')) {
            $cmd = $ai2.SelectSingleNode('AppCmdID'); $cmdId = if ($cmd) { $cmd.InnerText } else { $null }
            foreach ($img in $ai2.SelectNodes('Image')) {
                $d = $img.SelectSingleNode('Data'); if (-not $d) { continue }
                $clean = ($d.InnerText -replace '\s', '')
                if ($clean.Length -lt 16) { continue }
                try { $bytes = [Convert]::FromBase64String($clean) } catch { continue }
                $idxNode = $img.SelectSingleNode('Index')
                $suffix = if ($idxNode -and $idxNode.InnerText -ne '0') { '_' + $idxNode.InnerText } else { '' }
                Write-Payload $dir ($cmdId + $suffix) $bytes 'app-pushed' $xml.Name $cmdId $exe
                $n++; $pushed++
            }
        }
        if ($n -gt 0) { Write-Host ("     " + $xml.Name + "  -> $n  ($exe)") }
    }
}
if ($pushed -eq 0) { Write-Host '     none present - these are per-session; open the application first' -ForegroundColor DarkGray }

# ------------------------------------------------------------------------ index
$csv = Join-Path $Out 'INDEX.csv'
$index | Sort-Object Source, Origin, ActionID | Export-Csv -Path $csv -NoTypeInformation -Encoding UTF8

# A folder of 4000 files is not reviewable; the contact sheet is. Local relative <img>
# refs only - this material is 3Dconnexion's, so it is deliberately not self-contained
# and not publishable.
$html = Join-Path $Out 'INDEX.html'
$sb = New-Object Text.StringBuilder
[void]$sb.AppendLine('<!doctype html><meta charset="utf-8"><title>3DxWare icon dump</title>')
[void]$sb.AppendLine('<style>body{background:#12151c;color:#e6eaf2;font:13px/1.4 Segoe UI,system-ui,sans-serif;margin:24px}h1{font-size:20px}h2{font-size:15px;margin:26px 0 6px;color:#5abeff;border-bottom:1px solid #2a3040;padding-bottom:4px}.g{display:flex;flex-wrap:wrap;gap:6px}.c{width:96px;padding:6px;background:#1b1f27;border:1px solid #2a3040;border-radius:5px;text-align:center;overflow:hidden}.c img{width:40px;height:40px;object-fit:contain;background:#0d1017;border-radius:3px}.c div{font-size:10px;color:#9aa3b2;word-break:break-all;margin-top:4px;max-height:42px;overflow:hidden}</style>')
[void]$sb.AppendLine('<h1>3DxWare icon dump</h1><p style="color:#69748a">' + $index.Count + ' icons. Grouped by source, then by profile / application.</p>')
foreach ($grp in $index | Group-Object Source | Sort-Object Name) {
    [void]$sb.AppendLine('<h2>' + $grp.Name + ' &mdash; ' + $grp.Count + '</h2>')
    foreach ($sub in $grp.Group | Group-Object { Split-Path $_.File -Parent } | Sort-Object Name) {
        [void]$sb.AppendLine('<h2 style="font-size:13px;color:#e6eaf2;border:0;margin:14px 0 4px">' + [Net.WebUtility]::HtmlEncode($sub.Name) + ' (' + $sub.Count + ')</h2><div class="g">')
        foreach ($r in $sub.Group | Sort-Object ActionID) {
            $rel = ($r.File -replace '\\', '/')
            $lbl = [Net.WebUtility]::HtmlEncode($r.ActionID)
            [void]$sb.AppendLine('<div class="c"><img loading="lazy" src="' + [Uri]::EscapeUriString($rel) + '" alt=""><div>' + $lbl + '</div></div>')
        }
        [void]$sb.AppendLine('</div>')
    }
}
[IO.File]::WriteAllText($html, $sb.ToString(), [Text.Encoding]::UTF8)

Write-Host ''
Write-Host ("total: " + $index.Count + " icons") -ForegroundColor Green
$index | Group-Object Source | Sort-Object Name | ForEach-Object {
    Write-Host ("   " + $_.Name.PadRight(18) + $_.Count)
}
$index | Group-Object Format | Sort-Object Count -Descending | ForEach-Object {
    Write-Host ("   ." + $_.Name.PadRight(17) + $_.Count)
}
Write-Host ("index: " + $csv) -ForegroundColor Cyan
Write-Host ("       " + $html + "   <- open this one") -ForegroundColor Cyan
