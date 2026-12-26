<#
.SYNOPSIS
    Bumps StreamHub version, builds, commits, tags, and publishes a release.
.DESCRIPTION
    Starts from v1.0. When -Version is omitted, automatically increments x.(x+1)
    (e.g. 1.0 -> 1.1 -> 1.2). When -Version is specified (e.g. 1.0, 2.0, 1.2.1),
    uses that exact version.
.EXAMPLE
    .\scripts\release.ps1
    .\scripts\release.ps1 -Version 1.0
    .\scripts\release.ps1 -Version 2.0 -NoPush
#>
param(
    [string]$Version = "",
    [switch]$NoPush,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$cargoToml = Join-Path $repoRoot "src-tauri\Cargo.toml"
$tauriConf = Join-Path $repoRoot "src-tauri\tauri.conf.json"
$uiPackageJson = Join-Path $repoRoot "ui\package.json"

if (-not (Test-Path $cargoToml)) {
    throw "Cargo.toml not found at $cargoToml"
}

$content = Get-Content -Raw -Path $cargoToml
if ($content -notmatch '(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"') {
    throw "Could not parse current version from Cargo.toml"
}

$curMajor = [int]$Matches[1]
$curMinor = [int]$Matches[2]

if ([string]::IsNullOrWhiteSpace($Version)) {
    # Default bump: x.(x+1)
    $newMajor = $curMajor
    $newMinor = $curMinor + 1
    $newPatch = 0
} else {
    $clean = $Version.Trim().TrimStart('v', 'V')
    $parts = $clean.Split('.')
    if ($parts.Count -lt 2 -or $parts.Count -gt 3) {
        throw "Invalid version '$Version'. Expected format: X.Y or X.Y.Z (e.g. 1.0, 1.1, 2.0.1)"
    }
    $newMajor = [int]$parts[0]
    $newMinor = [int]$parts[1]
    $newPatch = if ($parts.Count -eq 3) { [int]$parts[2] } else { 0 }
}

$cargoVersion = "$newMajor.$newMinor.$newPatch"
$tagVersion = if ($newPatch -eq 0) { "v$newMajor.$newMinor" } else { "v$newMajor.$newMinor.$newPatch" }

Write-Host "Current Cargo.toml version : $curMajor.$curMinor.$($Matches[3])"
Write-Host "Target Cargo.toml version  : $cargoVersion"
Write-Host "Target GitHub release tag  : $tagVersion"

$updated = [regex]::Replace(
    $content,
    '(?m)^version\s*=\s*"\d+\.\d+\.\d+"',
    "version = `"$cargoVersion`"",
    1
)
$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllText($cargoToml, $updated, $utf8NoBom)
if (Test-Path $tauriConf) {
    $confContent = Get-Content -Raw -Path $tauriConf
    $confUpdated = [regex]::Replace(
        $confContent,
        '"version"\s*:\s*"\d+\.\d+\.\d+"',
        "`"version`": `"$cargoVersion`"",
        1
    )
    [System.IO.File]::WriteAllText($tauriConf, $confUpdated, $utf8NoBom)
}
if (Test-Path $uiPackageJson) {
    $pkgContent = Get-Content -Raw -Path $uiPackageJson
    $pkgUpdated = [regex]::Replace(
        $pkgContent,
        '"version"\s*:\s*"\d+\.\d+\.\d+"',
        "`"version`": `"$cargoVersion`"",
        1
    )
    [System.IO.File]::WriteAllText($uiPackageJson, $pkgUpdated, $utf8NoBom)
}

Push-Location $repoRoot
try {
    if (-not $SkipBuild) {
        Write-Host "Checking and building Svelte 5 frontend..."
        pnpm --dir ui check
        if ($LASTEXITCODE -ne 0) { throw "pnpm check failed" }
        pnpm --dir ui build
        if ($LASTEXITCODE -ne 0) { throw "pnpm build failed" }

        Write-Host "Running cargo test..."
        cargo test
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }

        Write-Host "Building release binary..."
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }

        Write-Host "Ensuring bundled runtime dependencies (Streamlink + mpv)..."
        & (Join-Path $PSScriptRoot "fetch-deps.ps1")
        if ($LASTEXITCODE -ne 0) { throw "fetch-deps.ps1 failed" }

        $distDir = Join-Path $repoRoot "dist"
        $stageDir = Join-Path $distDir "package"
        if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
        New-Item -ItemType Directory -Force -Path $stageDir | Out-Null
        New-Item -ItemType Directory -Force -Path "$stageDir\tools" | Out-Null
        Copy-Item "target\release\streamhub.exe" "$stageDir\streamhub.exe"
        Copy-Item "libmpv\libmpv-2.dll" "$stageDir\libmpv-2.dll"
        Copy-Item "deps\streamlink" "$stageDir\tools\streamlink" -Recurse
        if (Test-Path "deps\mpv") {
            Copy-Item "deps\mpv" "$stageDir\tools\mpv" -Recurse
        }
        $zipName = "StreamHub-$tagVersion-windows-x64.zip"
        $zipPath = Join-Path $distDir $zipName
        if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
        Compress-Archive -Path "$stageDir\*" -DestinationPath $zipPath -Force
        Write-Host "Packaged portable zip: $zipPath"

        # Build Windows installer (Inno Setup 6/7)
        $iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
        if (-not $iscc) {
            $candidates = @(
                (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 7\ISCC.exe"),
                "C:\Program Files\Inno Setup 7\ISCC.exe",
                "C:\Program Files (x86)\Inno Setup 7\ISCC.exe",
                (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
                "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
                "C:\Program Files\Inno Setup 6\ISCC.exe"
            )
            $iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
        }
        if (-not $iscc) {
            throw "Inno Setup (ISCC.exe) not found. Install it with: winget install --id JRSoftware.InnoSetup --exact --scope user"
        }
        $setupBaseName = "StreamHub-Setup-$tagVersion"
        $setupName = "$setupBaseName.exe"
        $setupPath = Join-Path $distDir $setupName
        if (Test-Path $setupPath) { Remove-Item -Force $setupPath }
        Write-Host "Building Windows installer ($setupName)..."
        & $iscc "/DMyAppVersion=$cargoVersion" "/DMyOutputBaseFilename=$setupBaseName" (Join-Path $repoRoot "installer\streamhub.iss")
        if ($LASTEXITCODE -ne 0 -or -not (Test-Path $setupPath)) {
            throw "Inno Setup build failed for $setupName"
        }
        Write-Host "Packaged installer: $setupPath"
    }

    $gitExe = (Get-Command git -ErrorAction SilentlyContinue).Source
    if (-not $gitExe -and (Test-Path "C:\Program Files\Git\cmd\git.exe")) {
        $gitExe = "C:\Program Files\Git\cmd\git.exe"
    }
    if (-not $gitExe) {
        Write-Warning "git not found in PATH; skipping commit/tag/push."
        return
    }

    & $gitExe add Cargo.toml Cargo.lock src-tauri/Cargo.toml src-tauri/tauri.conf.json ui/package.json
    $hasStaged = (& $gitExe diff --cached --name-only)
    if ($hasStaged) {
        & $gitExe commit -m "Release $tagVersion"
    }
    & $gitExe tag -a $tagVersion -m "Release $tagVersion"

    if (-not $NoPush) {
        & $gitExe push origin HEAD
        & $gitExe push origin $tagVersion --force

        if (-not $SkipBuild) {
            Write-Host "Publishing GitHub Release $tagVersion with local build assets..."
            $credOut = "protocol=https`nhost=github.com`n`n" | & $gitExe credential fill
            $token = ($credOut | Where-Object { $_ -like 'password=*' } | Select-Object -First 1) -replace '^password=',''
            if (-not $token) {
                throw "Could not retrieve GitHub token from git credential manager."
            }
            $headers = @{
                'Authorization' = "Bearer $token"
                'Accept'        = 'application/vnd.github+json'
                'User-Agent'    = 'StreamHub-Release'
            }
            $repoApi = 'https://api.github.com/repos/Shionebash/StreamHub'
            try {
                $rel = Invoke-RestMethod -Uri "$repoApi/releases/tags/$tagVersion" -Headers $headers
            } catch {
                $body = @{
                    tag_name               = $tagVersion
                    name                   = "StreamHub $tagVersion"
                    generate_release_notes = $true
                    draft                  = $false
                    prerelease             = $false
                } | ConvertTo-Json
                $rel = Invoke-RestMethod -Method Post -Uri "$repoApi/releases" -Headers $headers -Body $body -ContentType 'application/json'
            }
            $uploadBase = ($rel.upload_url -replace '\{\?name,label\}$','')
            foreach ($existing in $rel.assets) {
                if ($existing.name -in @('streamhub.exe', $zipName, $setupName)) {
                    Invoke-RestMethod -Method Delete -Uri $existing.url -Headers $headers | Out-Null
                }
            }
            foreach ($asset in @(
                @{ Path = $setupPath; Name = $setupName; Mime = 'application/vnd.microsoft.portable-executable' },
                @{ Path = $zipPath; Name = $zipName; Mime = 'application/zip' }
            )) {
                $uploadUrl = $uploadBase + '?name=' + [uri]::EscapeDataString($asset.Name)
                $up = Invoke-RestMethod -Method Post -Uri $uploadUrl -Headers $headers -InFile $asset.Path -ContentType $asset.Mime
                Write-Host "Uploaded: $($up.name) -> $($up.browser_download_url)"
            }
            Write-Host "Published release: $($rel.html_url)"
        }
    } else {
        Write-Host "Prepared tag $tagVersion locally (-NoPush)."
    }
} finally {
    Pop-Location
}
