param([switch]$SkipChecks)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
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
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
    $metadataText = & cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'Dependency metadata failed.' }
    $metadata = $metadataText | ConvertFrom-Json
    $package = $metadata.packages | Where-Object name -EQ 'noryx-savegame-toolbox'
    $deliveryName = 'noryx-savegame-toolbox-' + $package.version + '-windows-x64'
    $destination = Join-Path $PSScriptRoot ('dist/' + $deliveryName)
    New-Item -ItemType Directory -Force $destination | Out-Null
    Copy-Item -LiteralPath 'target/release/noryx-savegame-toolbox.exe' -Destination (Join-Path $destination 'noryx-savegame-toolbox.exe') -Force
    Copy-Item -LiteralPath 'README.md', 'LICENSE' -Destination $destination -Force
    Copy-Item -LiteralPath 'docs/VALIDATION.md' -Destination (Join-Path $destination 'VALIDATION.md') -Force
    $notices = [System.Text.StringBuilder]::new()
    [void]$notices.AppendLine('Third-party components used by NORYX Savegame Toolbox')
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
    $binaryHash = (Get-FileHash -LiteralPath (Join-Path $destination 'noryx-savegame-toolbox.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
    ($binaryHash + '  noryx-savegame-toolbox.exe') | Set-Content -LiteralPath (Join-Path $destination 'SHA256SUMS.txt') -Encoding ascii
    $archive = Join-Path $PSScriptRoot ('dist/' + $deliveryName + '.zip')
    Compress-Archive -Path (Join-Path $destination '*') -DestinationPath $archive -Force
    Write-Output ('Built ' + $archive)
} finally {
    Pop-Location
}
