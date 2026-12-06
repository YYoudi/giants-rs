param(
    [Parameter(Mandatory=$true)][string]$BuildDirectory,
    [Parameter(Mandatory=$true)][string]$DataRoot,
    [string]$MetadataExecutable,
    [string]$UserDataRoot,
    [switch]$CheckOnly
)
$ErrorActionPreference = 'Stop'

# Launch the common application, never the supplied original executable.
$BuildDirectory = (Resolve-Path -LiteralPath $BuildDirectory).Path
$DataRoot = (Resolve-Path -LiteralPath $DataRoot).Path
if (-not $MetadataExecutable) { $MetadataExecutable = Join-Path $DataRoot 'Giants.exe' }
$MetadataExecutable = (Resolve-Path -LiteralPath $MetadataExecutable).Path
if (-not (Test-Path -LiteralPath $MetadataExecutable -PathType Leaf)) {
    throw 'MetadataExecutable must name a compatible external PC executable.'
}
# Kabuto's body, camera and animation tables are acquired for one executable
# layout only (the same identity the application's metadata reader selects).
# Refuse the other known layouts here, before a window opens, instead of
# leaving an unexplained unavailable preview.
$metadataLength = (Get-Item -LiteralPath $MetadataExecutable).Length
if ($metadataLength -ne 1650688) {
    throw ("Kabuto requires the debug-reference executable as its metadata input (1650688 bytes). '{0}' is {1} bytes. Pass -MetadataExecutable '<compatible-PC-executable>'." -f $MetadataExecutable, $metadataLength)
}
if (-not (Test-Path -LiteralPath (Join-Path $DataRoot 'Bin/WorldList.bin') -PathType Leaf) -or
    -not (Test-Path -LiteralPath (Join-Path $DataRoot 'Bin/GTextEnglish.bin') -PathType Leaf) -or
    -not (Get-ChildItem -LiteralPath (Join-Path $DataRoot 'Bin') -File -Filter '*.gzp' | Select-Object -First 1)) {
    throw 'DataRoot must be the installed game directory containing Bin and its archives.'
}
if (-not $UserDataRoot) {
    $UserDataRoot = Join-Path (Split-Path -Parent $PSScriptRoot) '.local/kabuto-play/user'
}
$UserDataRoot = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($UserDataRoot)
$installation = $DataRoot.TrimEnd('\', '/')
$userDirectory = $UserDataRoot.TrimEnd('\', '/')
if ($userDirectory.Equals($installation, [StringComparison]::OrdinalIgnoreCase) -or
    $userDirectory.StartsWith($installation + '\', [StringComparison]::OrdinalIgnoreCase) -or
    $installation.StartsWith($userDirectory + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'UserDataRoot must be separate from the read-only installation.'
}
$executable = Join-Path $BuildDirectory 'giants-rs.exe'
$receipt = Get-Content -LiteralPath (Join-Path $BuildDirectory 'build-receipt.json') -Raw | ConvertFrom-Json
if ($receipt.source_commit -notmatch '^[a-f0-9]{40}$' -or
    $receipt.target -ne 'x86_64-pc-windows-gnu' -or
    (Get-FileHash -LiteralPath $executable -Algorithm SHA256).Hash.ToLowerInvariant() -ne $receipt.executable_sha256) {
    throw 'Executable does not match its GNU Windows build receipt.'
}
Write-Host "Common source build: $($receipt.source_commit)"
Write-Host 'Preview tools -> Browse all missions -> Kabuto first world -> Attack of the Evil Smarties.'
Write-Host 'Skip the partial opening. Physical WASD (ZQSD on AZERTY): move; mouse: turn/look; Left Alt: jump; Left Mouse: attack a creature in reach; Escape: menu.'
Write-Host 'Uses the saved Kabuto bindings. Adrenaline, capture, feeding, growth and complete campaign initialization remain incomplete.'
if ($CheckOnly) {
    Write-Output ([pscustomobject]@{
        executable = $executable
        source_commit = $receipt.source_commit
        executable_sha256 = $receipt.executable_sha256
        arguments = @('--mecc-menu', '--data-root', $DataRoot, '--user-data-root', $UserDataRoot)
        metadata_executable = $MetadataExecutable
        muted = $true
        replay = $false
    })
    return
}

# Diagnostics inherited from a development shell must not drive the player.
# Restore the calling shell even when the application fails.
$savedEnvironment = @{}
Get-ChildItem Env: | Where-Object Name -Like 'GIANTS_*' | ForEach-Object {
    $savedEnvironment[$_.Name] = $_.Value
}
try {
    foreach ($name in $savedEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($name, $null, 'Process')
    }
    $env:GIANTS_KABUTO_EXECUTABLE = $MetadataExecutable
    $env:GIANTS_AUDIO_MUTE = '1'
    if ($savedEnvironment.ContainsKey('GIANTS_INSPECTION_FONT')) {
        $env:GIANTS_INSPECTION_FONT = $savedEnvironment['GIANTS_INSPECTION_FONT']
    }
    New-Item -ItemType Directory -Force -Path $UserDataRoot | Out-Null
    # GUI-subsystem applications may return from PowerShell's call operator
    # without setting LASTEXITCODE. Wait explicitly, preserving the launch
    # environment and passing paths as separate arguments (including spaces).
    $startInfo = [System.Diagnostics.ProcessStartInfo]::new()
    $startInfo.FileName = $executable
    $startInfo.UseShellExecute = $false
    # Windows PowerShell 5.1 (.NET Framework) has no ArgumentList: build the
    # command line with one quoted field per argument, valid under both hosts.
    $startInfo.Arguments = (@('--mecc-menu', '--data-root', $DataRoot, '--user-data-root', $UserDataRoot) | ForEach-Object {
        if ($_ -notmatch '[\s"]') { $_ } else { '"' + (($_ -replace '(\\*)"', '$1$1\"') -replace '(\\+)$', '$1$1') + '"' }
    }) -join ' '
    $gameProcess = [System.Diagnostics.Process]::Start($startInfo)
    try {
        $gameProcess.WaitForExit()
        if ($gameProcess.ExitCode -ne 0) { throw "Common application exited with code $($gameProcess.ExitCode)." }
    } finally { $gameProcess.Dispose() }
} finally {
    Get-ChildItem Env: | Where-Object Name -Like 'GIANTS_*' | ForEach-Object {
        [Environment]::SetEnvironmentVariable($_.Name, $null, 'Process')
    }
    foreach ($name in $savedEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($name, $savedEnvironment[$name], 'Process')
    }
}
