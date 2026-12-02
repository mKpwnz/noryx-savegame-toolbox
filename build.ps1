param([switch]$SkipChecks)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
function Preserve-LockedExecutable([string]$RelativePath) {
    $releaseRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot 'target/release'))
    $targetPath = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot $RelativePath))
    if ((Split-Path -Parent $targetPath) -ne $releaseRoot) { throw 'Executable path escaped release directory.' }
    if (-not (Test-Path -LiteralPath $targetPath)) { return }
    try {
        $stream = [System.IO.File]::Open($targetPath, 'Open', 'ReadWrite', 'None')
        $stream.Dispose()
    } catch [System.IO.IOException] {
        $preservedPath = Join-Path $releaseRoot (([System.IO.Path]::GetFileNameWithoutExtension($targetPath)) + '-running-' + [guid]::NewGuid().ToString('N') + '.exe')
        if ((Split-Path -Parent $preservedPath) -ne $releaseRoot) { throw 'Preserved path escaped release directory.' }
        Move-Item -LiteralPath $targetPath -Destination $preservedPath
        Write-Output ('Preserved running build at ' + $preservedPath)
    }
}
Push-Location $PSScriptRoot
try {
    if (-not $SkipChecks) {
        & cargo fmt --check
        if ($LASTEXITCODE -ne 0) { throw 'Formatting failed.' }
        & cargo clippy --all-targets --locked -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw 'Clippy failed.' }
        & cargo test --locked
        if ($LASTEXITCODE -ne 0) { throw 'Tests failed.' }
    }
    Preserve-LockedExecutable 'target/release/noryx-uptime-tools.exe'
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
    $metadataText = & cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'Dependency metadata failed.' }
    $metadata = $metadataText | ConvertFrom-Json
    $package = $metadata.packages | Where-Object name -EQ 'noryx-uptime-tools'
    $assetOutput = Join-Path $PSScriptRoot 'target/asset-verification.json'
    $assetError = Join-Path $PSScriptRoot 'target/asset-verification.stderr.txt'
    $assetProcess = Start-Process -FilePath (Join-Path $PSScriptRoot 'target/release/noryx-uptime-tools.exe') -ArgumentList '--verify-assets' -WindowStyle Hidden -RedirectStandardOutput $assetOutput -RedirectStandardError $assetError -PassThru
    if (-not $assetProcess.WaitForExit(30000)) {
        $assetProcess.Kill()
        throw 'Embedded icon verification timed out.'
    }
    if ($assetProcess.ExitCode -ne 0) { throw ('Embedded icon verification failed: ' + (Get-Content -LiteralPath $assetError -Raw)) }
    $assetText = Get-Content -LiteralPath $assetOutput -Raw
    $assets = $assetText | ConvertFrom-Json
    if (-not $assets.exe_icon_resource -or $assets.icon_frames -ne 7 -or $assets.version -ne $package.version) {
        throw 'Embedded asset report does not match the release.'
    }
    $versionInfo = [System.Diagnostics.FileVersionInfo]::GetVersionInfo((Join-Path $PSScriptRoot 'target/release/noryx-uptime-tools.exe'))
    if ($versionInfo.CompanyName -ne 'NORYX' -or $versionInfo.ProductName -ne 'NORYX | Uptime Tools' -or $versionInfo.ProductVersion -ne $package.version) {
        throw 'Windows product/version metadata does not match the release.'
    }
    $deliveryName = 'noryx-uptime-tools-' + $package.version + '-windows-x64'
    $destination = Join-Path $PSScriptRoot ('dist/' + $deliveryName)
    New-Item -ItemType Directory -Force $destination | Out-Null
    Copy-Item -LiteralPath 'target/release/noryx-uptime-tools.exe' -Destination (Join-Path $destination 'noryx-uptime-tools.exe') -Force
    Copy-Item -LiteralPath 'README.md', 'LICENSE' -Destination $destination -Force
    Copy-Item -LiteralPath 'docs/VALIDATION.md' -Destination (Join-Path $destination 'VALIDATION.md') -Force
    $docsDestination = Join-Path $destination 'docs'
    New-Item -ItemType Directory -Force $docsDestination | Out-Null
    Copy-Item -LiteralPath 'docs/VALIDATION.md', 'docs/DIAGNOSTICS.md', 'docs/RELEASE_NOTES.md', 'docs/PREVIEW_TOOLS.md' -Destination $docsDestination -Force
    $notices = [System.Text.StringBuilder]::new()
    [void]$notices.AppendLine('Third-party components used by NORYX | Uptime Tools')
    if ($metadata.packages.Count -gt 1024) { throw 'Dependency count exceeds build bound.' }
    foreach ($dependency in ($metadata.packages | Sort-Object name, version)) {
        if ($dependency.name -eq $package.name) { continue }
        [void]$notices.AppendLine("`n============================================================")
        [void]$notices.AppendLine($dependency.name + ' ' + $dependency.version + ' | ' + $dependency.license)
        $folder = Split-Path -Parent $dependency.manifest_path
        $licenseFiles = @(Get-ChildItem -LiteralPath $folder -File | Where-Object Name -Match '^(LICENSE|COPYING|NOTICE)' | Select-Object -First 16)
        foreach ($licenseFile in $licenseFiles) {
            if ($licenseFile.Length -gt 4MB) { throw 'Oversized dependency notice.' }
            [void]$notices.AppendLine("`n" + $licenseFile.Name + "`n")
            [void]$notices.AppendLine((Get-Content -LiteralPath $licenseFile.FullName -Raw))
        }
    }
    $notices.ToString() | Set-Content -LiteralPath (Join-Path $destination 'THIRD_PARTY_NOTICES.txt') -Encoding utf8
    $binaryHash = (Get-FileHash -LiteralPath (Join-Path $destination 'noryx-uptime-tools.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
    ($binaryHash + '  noryx-uptime-tools.exe') | Set-Content -LiteralPath (Join-Path $destination 'SHA256SUMS.txt') -Encoding ascii
    $archive = Join-Path $PSScriptRoot ('dist/' + $deliveryName + '.zip')
    Compress-Archive -Path (Join-Path $destination '*') -DestinationPath $archive -Force
    $archiveHash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
    @(($binaryHash + '  noryx-uptime-tools.exe'), ($archiveHash + '  ' + [System.IO.Path]::GetFileName($archive))) | Set-Content -LiteralPath (Join-Path $destination 'SHA256SUMS.txt') -Encoding ascii
    Preserve-LockedExecutable 'target/release/noryx-savegame-toolbox.exe'
    Copy-Item -LiteralPath 'target/release/noryx-uptime-tools.exe' -Destination 'target/release/noryx-savegame-toolbox.exe' -Force
    Write-Output ('Latest test executable: ' + (Join-Path $PSScriptRoot 'target/release/noryx-uptime-tools.exe'))
    Write-Output ('Built ' + $archive)
} finally {
    Pop-Location
}
