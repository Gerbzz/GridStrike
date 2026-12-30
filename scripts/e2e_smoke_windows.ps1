<#
.SYNOPSIS
    Live Windows desktop end-to-end smoke test for GridStrike (`gridstrike.exe --control`).
.DESCRIPTION
    Launches the real compiled `gridstrike.exe` desktop window with `GRIDCRAFT_NO_PREFS=1`
    and a dedicated loopback control token, then drives live UI inspection, theme switching,
    cell editing, formula recalculation, undo/redo, `.xlsx` save, `.csv`/`.html`/`.pdf` export,
    interactive dialog verification, and live `ui.screenshot` PNG capture.
#>
[CmdletBinding()]
param(
    [Alias('Binary')]
    [string]$BinaryPath = '',
    [Alias('OutDir')]
    [string]$ScreenshotDir = ''
)

$ErrorActionPreference = 'Stop'

function Resolve-GridStrikeBinary {
    param([string]$Requested)
    if ($Requested -and (Test-Path $Requested)) {
        return (Resolve-Path $Requested).Path
    }
    $candidates = @(
        (Join-Path $env:CARGO_TARGET_DIR 'release\gridstrike.exe'),
        (Join-Path $env:CARGO_TARGET_DIR 'debug\gridstrike.exe'),
        (Join-Path $PSScriptRoot '..\target\release\gridstrike.exe'),
        (Join-Path $PSScriptRoot '..\target\debug\gridstrike.exe')
    ) | Where-Object { $_ -and (Test-Path $_) }
    $found = $candidates | Select-Object -First 1
    if (-not $found) {
        throw "gridstrike.exe not found. Pass -BinaryPath or build with cargo build --release -p gridcraft --bin gridstrike."
    }
    return (Resolve-Path $found).Path
}

function Get-FreeLoopbackPort {
    $listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $port = ([System.Net.IPEndPoint]$listener.LocalEndpoint).Port
    $listener.Stop()
    return $port
}

function New-HexToken {
    $bytes = New-Object byte[] 32
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $rng.GetBytes($bytes)
    $rng.Dispose()
    return ([System.BitConverter]::ToString($bytes) -replace '-', '').ToLowerInvariant()
}

function Invoke-ControlRpc {
    param(
        [System.IO.StreamWriter]$Writer,
        [System.IO.StreamReader]$Reader,
        [int]$Id,
        [string]$Method,
        [hashtable]$Params
    )
    $req = @{
        id     = $Id
        method = $Method
        params = $Params
    } | ConvertTo-Json -Compress -Depth 8
    $Writer.WriteLine($req)
    $Writer.Flush()
    $line = $Reader.ReadLine()
    if (-not $line) {
        throw "Control channel closed unexpectedly while waiting for response to $Method (id=$Id)."
    }
    $resp = $line | ConvertFrom-Json
    if (-not $resp.ok) {
        throw "Control RPC $Method failed: $($resp.error)"
    }
    return $resp.result
}

function Invoke-ScreenshotRpc {
    param(
        [System.IO.StreamWriter]$Writer,
        [System.IO.StreamReader]$Reader,
        [ref]$IdRef,
        [string]$Path
    )
    for ($attempt = 1; $attempt -le 4; $attempt++) {
        try {
            $idVal = $IdRef.Value
            $IdRef.Value = $idVal + 1
            return Invoke-ControlRpc -Writer $Writer -Reader $Reader -Id $idVal -Method 'ui.screenshot' -Params @{ path = $Path }
        } catch {
            if ($attempt -ge 4 -or $_.Exception.Message -notmatch 'changed while the capture was queued') {
                throw
            }
            Start-Sleep -Milliseconds 400
        }
    }
}

function Assert-ValidPng {
    param([string]$Path, [string]$Label)
    if (-not (Test-Path $Path)) {
        throw "Expected PNG screenshot missing ($Label): $Path"
    }
    $bytes = [System.IO.File]::ReadAllBytes($Path)
    if ($bytes.Length -lt 1024) {
        throw "PNG screenshot too small ($Label, $($bytes.Length) bytes): $Path"
    }
    $sig = [byte[]](0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A)
    for ($i = 0; $i -lt 8; $i++) {
        if ($bytes[$i] -ne $sig[$i]) {
            throw "Invalid PNG header ($Label): $Path"
        }
    }
}

$exe = Resolve-GridStrikeBinary -Requested $BinaryPath
$port = Get-FreeLoopbackPort
$token = New-HexToken
$workDir = Join-Path ([System.IO.Path]::GetTempPath()) ("gridstrike-live-e2e-" + [System.Guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Force -Path $workDir | Out-Null

$shotOut = if ($ScreenshotDir) {
    New-Item -ItemType Directory -Force -Path $ScreenshotDir | Out-Null
    (Resolve-Path $ScreenshotDir).Path
} else {
    $workDir
}

$stdoutLog = Join-Path $workDir 'stdout.log'
$stderrLog = Join-Path $workDir 'stderr.log'
$proc = $null
$client = $null

try {
    Write-Host "[e2e] Launching $exe on 127.0.0.1:$port"
    $prevNoPrefs = $env:GRIDCRAFT_NO_PREFS
    $env:GRIDCRAFT_NO_PREFS = '1'
    $argString = "--control $port --control-token $token --automation-read-root `"$workDir`" --automation-write-root `"$workDir`""
    $proc = Start-Process -FilePath $exe -ArgumentList $argString -RedirectStandardOutput $stdoutLog -RedirectStandardError $stderrLog -PassThru
    $env:GRIDCRAFT_NO_PREFS = $prevNoPrefs

    # Wait up to 45s for loopback control port to accept connections (covers Windows Defender cold start).
    $deadline = (Get-Date).AddSeconds(45)
    $connected = $false
    while ((Get-Date) -lt $deadline) {
        if ($proc.HasExited) {
            $errText = if (Test-Path $stderrLog) { Get-Content $stderrLog -Raw } else { '' }
            throw "gridstrike.exe exited prematurely with code $($proc.ExitCode). stderr: $errText"
        }
        try {
            $client = New-Object System.Net.Sockets.TcpClient
            $client.Connect('127.0.0.1', $port)
            $connected = $true
            break
        } catch {
            if ($client) { $client.Dispose(); $client = $null }
            Start-Sleep -Milliseconds 200
        }
    }
    if (-not $connected) {
        $errText = if (Test-Path $stderrLog) { Get-Content $stderrLog -Raw } else { '' }
        $outText = if (Test-Path $stdoutLog) { Get-Content $stdoutLog -Raw } else { '' }
        throw "Timed out waiting for GridStrike control server on 127.0.0.1:$port (exited=$($proc.HasExited)). stdout: $outText stderr: $errText"
    }

    $stream = $client.GetStream()
    $stream.ReadTimeout = 20000
    $stream.WriteTimeout = 20000
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    $reader = New-Object System.IO.StreamReader($stream, $utf8NoBom)
    $writer = New-Object System.IO.StreamWriter($stream, $utf8NoBom)
    $id = 1

    # 1. Authenticate over loopback.
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'auth' -Params @{ token = $token }
    Write-Host "[e2e] Authenticated to live GridStrike desktop instance."

    # 2. Load Sales sample and close the initial empty workbook so only one window/document stays active.
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'file.new' -Params @{ sample = 'sales' }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'file.close' -Params @{ doc = 1; force = $true }
    Start-Sleep -Milliseconds 600
    $inspect = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'ui.inspect' -Params @{}
    if ($inspect.message) {
        throw "Unexpected startup alert dialog: $($inspect.message)"
    }
    Write-Host "[e2e] Initial inspect OK (tab=$($inspect.ribbonTab))"

    # 3. Live Light theme screenshot capture.
    $lightTmp = Join-Path $workDir 'live-windows-light.png'
    $shotLight = Invoke-ScreenshotRpc -Writer $writer -Reader $reader -IdRef ([ref]$id) -Path $lightTmp
    Assert-ValidPng -Path $lightTmp -Label 'live-light'
    $lightPng = Join-Path $shotOut 'live-windows-light.png'
    if ($lightTmp -ne $lightPng) { Copy-Item -Force $lightTmp $lightPng }
    Write-Host "[e2e] Captured live Light theme screenshot: $lightPng ($($shotLight.width)x$($shotLight.height))"

    # 4. Switch to Spotify Dark + PWDS Strike Orange (Dark Canvas) and capture live screenshot.
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'ui.set' -Params @{ dark = $true }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'engine.execute' -Params @{ command = 'view.darkCanvas'; params = @{ on = $true } }
    Start-Sleep -Milliseconds 450
    $darkTmp = Join-Path $workDir 'live-windows-dark.png'
    $shotDark = Invoke-ScreenshotRpc -Writer $writer -Reader $reader -IdRef ([ref]$id) -Path $darkTmp
    Assert-ValidPng -Path $darkTmp -Label 'live-dark'
    $darkPng = Join-Path $shotOut 'live-windows-dark.png'
    if ($darkTmp -ne $darkPng) { Copy-Item -Force $darkTmp $darkPng }
    Write-Host "[e2e] Captured live Spotify-Dark + Strike Orange screenshot: $darkPng ($($shotDark.width)x$($shotDark.height))"
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'ui.set' -Params @{ dark = $false }

    # 5. Live workbook edit, formula recalculation, undo/redo, and save/export round-trip.
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'cell.set' -Params @{ cell = 'A20'; input = '15' }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'cell.set' -Params @{ cell = 'A21'; input = '27' }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'cell.set' -Params @{ cell = 'A22'; input = '=SUM(A20:A21)' }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'edit.undo' -Params @{}
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'edit.redo' -Params @{}

    $xlsxPath = Join-Path $workDir 'smoke.xlsx'
    $csvPath  = Join-Path $workDir 'smoke.csv'
    $htmlPath = Join-Path $workDir 'smoke.html'
    $pdfPath  = Join-Path $workDir 'smoke.pdf'
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'file.save' -Params @{ path = $xlsxPath }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'file.exportCsv' -Params @{ path = $csvPath }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'file.exportHtml' -Params @{ path = $htmlPath }
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'file.exportPdf' -Params @{ path = $pdfPath }

    foreach ($p in @($xlsxPath, $csvPath, $htmlPath, $pdfPath)) {
        if (-not (Test-Path $p) -or (Get-Item $p).Length -lt 32) {
            throw "Export/save artifact missing or empty: $p"
        }
    }
    $csvText = Get-Content $csvPath -Raw
    if ($csvText -notmatch '42') {
        throw "Expected recalculated formula result 42 in exported CSV."
    }
    Write-Host "[e2e] Live edit + recalc + undo/redo + XLSX/CSV/HTML/PDF export round-trip PASSED."

    # 6. Interactive dialog smoke check (What-If Scenario Manager, Data Table, Statistics, Shortcuts).
    foreach ($dlg in @('scenarioManager', 'dataTable', 'statistics', 'shortcuts')) {
        $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'ui.dialog' -Params @{ name = $dlg }
        $insp = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'ui.inspect' -Params @{}
        if ($insp.dialog.name -ne $dlg) {
            throw "Expected dialog '$dlg', got '$($insp.dialog.name)'"
        }
        $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'ui.dialog.cancel' -Params @{}
    }
    Write-Host "[e2e] Live interactive dialogs PASSED."

    # 7. Clean close.
    $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'file.close' -Params @{ force = $true }
    try {
        $null = Invoke-ControlRpc -Writer $writer -Reader $reader -Id ($id++) -Method 'app.quit' -Params @{}
    } catch { }
    if (-not $proc.WaitForExit(10000)) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }

    if (Test-Path $stderrLog) {
        $errOut = Get-Content $stderrLog -Raw
        if ($errOut -match 'panicked at|internal error:') {
            throw "Panic detected in gridstrike.exe stderr: $errOut"
        }
    }
    Write-Host "[e2e] ALL LIVE WINDOWS DESKTOP SMOKE CHECKS PASSED!"
} finally {
    if ($client) { $client.Dispose() }
    if ($proc -and -not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path $workDir) {
        Remove-Item -Recurse -Force $workDir -ErrorAction SilentlyContinue
    }
}
