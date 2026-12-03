<#
.SYNOPSIS
    Downloads and stages portable Windows x64 runtime dependencies (Streamlink + mpv)
    into `deps/` so StreamHub's installer and portable archive work out of the box.
.EXAMPLE
    .\scripts\fetch-deps.ps1
    .\scripts\fetch-deps.ps1 -Force
#>
param(
    [switch]$Force,
    [switch]$SkipMpv
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$depsDir = Join-Path $repoRoot "deps"
$streamlinkDir = Join-Path $depsDir "streamlink"
$mpvDir = Join-Path $depsDir "mpv"
$manifestPath = Join-Path $depsDir "versions.json"

New-Item -ItemType Directory -Force -Path $depsDir | Out-Null

$headers = @{
    "User-Agent" = "StreamHub-DepsFetcher"
    "Accept"     = "application/vnd.github+json"
}
if ($env:GITHUB_TOKEN) {
    $headers["Authorization"] = "Bearer $($env:GITHUB_TOKEN)"
}

$manifest = @{}
if (Test-Path $manifestPath) {
    try {
        $parsed = Get-Content -Raw -Path $manifestPath | ConvertFrom-Json
        foreach ($prop in $parsed.PSObject.Properties) {
            $manifest[$prop.Name] = $prop.Value
        }
    } catch {
        $manifest = @{}
    }
}

function Expand-ArchiveAuto {
    param(
        [Parameter(Mandatory)][string]$ArchivePath,
        [Parameter(Mandatory)][string]$DestinationDir
    )
    if (Test-Path $DestinationDir) {
        Remove-Item -Recurse -Force $DestinationDir
    }
    New-Item -ItemType Directory -Force -Path $DestinationDir | Out-Null

    if ($ArchivePath -like "*.zip") {
        Expand-Archive -LiteralPath $ArchivePath -DestinationPath $DestinationDir -Force
        return
    }

    $sevenZip = (Get-Command 7z -ErrorAction SilentlyContinue).Source
    if (-not $sevenZip -and (Test-Path "C:\Program Files\7-Zip\7z.exe")) {
        $sevenZip = "C:\Program Files\7-Zip\7z.exe"
    }
    if ($sevenZip) {
        & $sevenZip x $ArchivePath "-o$DestinationDir" -y | Out-Null
        if ($LASTEXITCODE -ne 0) {
            throw "7z failed extracting $ArchivePath (exit $LASTEXITCODE)"
        }
        return
    }

    $tarExe = (Get-Command tar.exe -ErrorAction SilentlyContinue).Source
    if ($tarExe) {
        & $tarExe -xf $ArchivePath -C $DestinationDir
        if ($LASTEXITCODE -ne 0) {
            throw "tar failed extracting $ArchivePath (exit $LASTEXITCODE)"
        }
        return
    }

    throw "Neither 7z nor tar.exe is available to extract $ArchivePath"
}

function Flatten-SingleTopDir {
    param([Parameter(Mandatory)][string]$Dir)
    $entries = @(Get-ChildItem -LiteralPath $Dir -Force)
    if ($entries.Count -eq 1 -and $entries[0].PSIsContainer) {
        $inner = $entries[0].FullName
        Get-ChildItem -LiteralPath $inner -Force | ForEach-Object {
            Move-Item -LiteralPath $_.FullName -Destination $Dir -Force
        }
        Remove-Item -LiteralPath $inner -Force
    }
}

# 1. Streamlink (required for resolving Twitch HLS streams)
$slExe = Join-Path $streamlinkDir "bin\streamlink.exe"
$slAltExe = Join-Path $streamlinkDir "streamlink.exe"
if ($Force -or (-not (Test-Path $slExe) -and -not (Test-Path $slAltExe))) {
    Write-Host "Fetching latest Streamlink Windows x64 portable build..."
    $slRelease = Invoke-RestMethod -Uri "https://api.github.com/repos/streamlink/windows-builds/releases/latest" -Headers $headers
    $slAsset = $slRelease.assets | Where-Object {
        $_.name -match '^streamlink-.*x86_64\.zip$'
    } | Select-Object -First 1
    if (-not $slAsset) {
        throw "Could not find Windows x86_64 portable zip in streamlink/windows-builds release $($slRelease.tag_name)"
    }

    $tmpZip = Join-Path $env:TEMP $slAsset.name
    Write-Host "Downloading $($slAsset.name) ($([math]::Round($slAsset.size / 1MB, 1)) MB)..."
    Invoke-WebRequest -Uri $slAsset.browser_download_url -OutFile $tmpZip -UseBasicParsing

    Write-Host "Extracting Streamlink to $streamlinkDir..."
    Expand-ArchiveAuto -ArchivePath $tmpZip -DestinationDir $streamlinkDir
    Flatten-SingleTopDir -Dir $streamlinkDir
    Remove-Item -LiteralPath $tmpZip -Force -ErrorAction SilentlyContinue

    if (-not (Test-Path $slExe) -and -not (Test-Path $slAltExe)) {
        throw "Streamlink extraction succeeded but streamlink.exe was not found in $streamlinkDir"
    }
    $manifest["streamlink"] = $slRelease.tag_name
    Write-Host "Streamlink $($slRelease.tag_name) ready."
} else {
    Write-Host "Streamlink already staged in $streamlinkDir (use -Force to re-download)."
}

# 2. mpv (external player & multi-stream grid)
$mpvExe = Join-Path $mpvDir "mpv.exe"
if (-not $SkipMpv) {
    if ($Force -or -not (Test-Path $mpvExe)) {
        Write-Host "Fetching latest mpv Windows x64 portable build..."
        $mpvRelease = Invoke-RestMethod -Uri "https://api.github.com/repos/zhongfly/mpv-winbuild/releases/latest" -Headers $headers
        $mpvAsset = $mpvRelease.assets | Where-Object {
            $_.name -match '^mpv-x86_64-.*\.7z$' -and $_.name -notmatch 'v3|dev|debug'
        } | Select-Object -First 1
        if (-not $mpvAsset) {
            throw "Could not find Windows x86_64 .7z asset in zhongfly/mpv-winbuild release $($mpvRelease.tag_name)"
        }

        $tmp7z = Join-Path $env:TEMP $mpvAsset.name
        Write-Host "Downloading $($mpvAsset.name) ($([math]::Round($mpvAsset.size / 1MB, 1)) MB)..."
        Invoke-WebRequest -Uri $mpvAsset.browser_download_url -OutFile $tmp7z -UseBasicParsing

        Write-Host "Extracting mpv to $mpvDir..."
        Expand-ArchiveAuto -ArchivePath $tmp7z -DestinationDir $mpvDir
        Flatten-SingleTopDir -Dir $mpvDir
        Remove-Item -LiteralPath $tmp7z -Force -ErrorAction SilentlyContinue

        # Remove bundled mpv installer helper folder if present (not needed when bundled)
        $mpvInstallerDir = Join-Path $mpvDir "installer"
        if (Test-Path $mpvInstallerDir) {
            Remove-Item -LiteralPath $mpvInstallerDir -Recurse -Force -ErrorAction SilentlyContinue
        }

        if (-not (Test-Path $mpvExe)) {
            throw "mpv extraction succeeded but mpv.exe was not found in $mpvDir"
        }
        $manifest["mpv"] = $mpvRelease.tag_name
        Write-Host "mpv $($mpvRelease.tag_name) ready."
    } else {
        Write-Host "mpv already staged in $mpvDir (use -Force to re-download)."
    }
}

$manifest | ConvertTo-Json | Set-Content -Path $manifestPath -Encoding UTF8
Write-Host "All dependencies staged in $depsDir."
