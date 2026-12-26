//! Automatic update checker and installer using GitHub Releases.
//!
//! Checks `https://api.github.com/repos/Shionebash/StreamHub/releases/latest`,
//! compares semantic versions (supporting both `x.y` and `x.y.z` tags),
//! downloads the Windows release asset (`.zip` or `.exe`), and swaps the
//! running binary cleanly via a detached helper script.

use anyhow::{anyhow, bail, Context, Result};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub const REPO_OWNER: &str = "Shionebash";
pub const REPO_NAME: &str = "StreamHub";
pub const RELEASES_PAGE: &str = "https://github.com/Shionebash/StreamHub/releases";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

const LATEST_API_URL: &str =
    "https://api.github.com/repos/Shionebash/StreamHub/releases/latest";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateAssetKind {
    /// Windows installer (Inno Setup `StreamHub-Setup-*.exe`).
    Installer,
    /// Portable archive (`StreamHub-*-windows-x64.zip`).
    Zip,
    /// Raw standalone executable (`streamhub.exe`).
    StandaloneExe,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInfo {
    pub tag: String,
    pub version_label: String,
    pub html_url: String,
    pub notes: String,
    pub asset_name: Option<String>,
    pub asset_kind: Option<UpdateAssetKind>,
    pub download_url: Option<String>,
    pub checksum_url: Option<String>,
}

#[derive(Clone, Debug)]
pub enum UpdateCheck {
    UpToDate {
        current: String,
        latest: Option<String>,
    },
    Available(ReleaseInfo),
}

#[derive(Clone, Debug)]
pub struct StagedUpdate {
    pub file_path: PathBuf,
    pub kind: UpdateAssetKind,
    pub version_label: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    browser_download_url: String,
}

/// Parses `v1.0`, `1.2`, `v1.2.3`, or `1.0.0-rc1` into `(major, minor, patch)`.
pub fn parse_version(raw: &str) -> Option<(u64, u64, u64)> {
    let cleaned = raw
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()?
        .trim();
    if cleaned.is_empty() {
        return None;
    }
    let mut parts = cleaned.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next().unwrap_or("0").parse().ok()?;
    let patch: u64 = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

/// Returns `true` when `remote_tag` represents a strictly newer version than `current`.
pub fn is_newer(remote_tag: &str, current: &str) -> bool {
    match (parse_version(remote_tag), parse_version(current)) {
        (Some(remote), Some(local)) => remote > local,
        _ => false,
    }
}

/// Formats a version for UI display (`1.0.0` -> `v1.0`, `1.2.3` -> `v1.2.3`).
pub fn display_version(raw: &str) -> String {
    match parse_version(raw) {
        Some((major, minor, 0)) => format!("v{major}.{minor}"),
        Some((major, minor, patch)) => format!("v{major}.{minor}.{patch}"),
        None => raw.trim().to_string(),
    }
}

/// Returns `true` when StreamHub is running from an installed Inno Setup directory.
pub fn is_installed_mode() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("unins000.exe").exists()))
        .unwrap_or(false)
}

fn classify_asset(name: &str) -> Option<UpdateAssetKind> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".zip") {
        return Some(UpdateAssetKind::Zip);
    }
    if lower.ends_with(".exe") {
        if lower.contains("setup") || lower.contains("installer") {
            return Some(UpdateAssetKind::Installer);
        }
        return Some(UpdateAssetKind::StandaloneExe);
    }
    None
}

fn select_windows_asset_for_mode(
    assets: &[GithubAsset],
    installed: bool,
) -> Option<(&GithubAsset, UpdateAssetKind)> {
    let find_kind = |target: UpdateAssetKind| {
        assets.iter().find_map(|a| {
            if a.browser_download_url.is_empty() {
                return None;
            }
            let kind = classify_asset(&a.name)?;
            if kind == target {
                Some((a, kind))
            } else {
                None
            }
        })
    };

    let priority = if installed {
        [
            UpdateAssetKind::Installer,
            UpdateAssetKind::Zip,
            UpdateAssetKind::StandaloneExe,
        ]
    } else {
        [
            UpdateAssetKind::Zip,
            UpdateAssetKind::StandaloneExe,
            UpdateAssetKind::Installer,
        ]
    };

    for kind in priority {
        if let Some(found) = find_kind(kind) {
            return Some(found);
        }
    }
    None
}

fn select_windows_asset(assets: &[GithubAsset]) -> Option<(&GithubAsset, UpdateAssetKind)> {
    select_windows_asset_for_mode(assets, is_installed_mode())
}

/// Queries GitHub Releases for the latest release of `Shionebash/StreamHub`.
pub fn check_latest() -> Result<UpdateCheck> {
    let http = Client::builder()
        .user_agent(format!("StreamHub/{CURRENT_VERSION}"))
        .timeout(Duration::from_secs(12))
        .build()
        .context("could not create HTTP client")?;

    let resp = http
        .get(LATEST_API_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .context("could not reach GitHub Releases")?;

    let status = resp.status();
    if status.as_u16() == 404 {
        return Ok(UpdateCheck::UpToDate {
            current: display_version(CURRENT_VERSION),
            latest: None,
        });
    }
    if !status.is_success() {
        let body = resp.text().unwrap_or_default();
        bail!(
            "GitHub respondió {status}: {}",
            body.chars().take(180).collect::<String>()
        );
    }

    let release: GithubRelease = resp
        .json()
        .context("invalid JSON response from GitHub Releases")?;

    if release.draft || release.prerelease || release.tag_name.trim().is_empty() {
        return Ok(UpdateCheck::UpToDate {
            current: display_version(CURRENT_VERSION),
            latest: None,
        });
    }

    let latest_label = display_version(&release.tag_name);
    if !is_newer(&release.tag_name, CURRENT_VERSION) {
        return Ok(UpdateCheck::UpToDate {
            current: display_version(CURRENT_VERSION),
            latest: Some(latest_label),
        });
    }

    let asset = select_windows_asset(&release.assets);
    let checksum_url = asset.and_then(|(a, _)| select_checksum_asset(&release.assets, &a.name));
    let html_url = if release.html_url.trim().is_empty() {
        RELEASES_PAGE.to_string()
    } else {
        release.html_url
    };

    Ok(UpdateCheck::Available(ReleaseInfo {
        tag: release.tag_name,
        version_label: latest_label,
        html_url,
        notes: release.body.trim().to_string(),
        asset_name: asset.map(|(a, _)| a.name.clone()),
        asset_kind: asset.map(|(_, kind)| kind),
        download_url: asset.map(|(a, _)| a.browser_download_url.clone()),
        checksum_url,
    }))
}

fn select_checksum_asset(assets: &[GithubAsset], asset_name: &str) -> Option<String> {
    let target_direct = format!("{asset_name}.sha256").to_ascii_lowercase();
    if let Some(a) = assets.iter().find(|a| {
        !a.browser_download_url.is_empty() && a.name.to_ascii_lowercase() == target_direct
    }) {
        return Some(a.browser_download_url.clone());
    }
    assets.iter().find_map(|a| {
        if a.browser_download_url.is_empty() {
            return None;
        }
        let lower = a.name.to_ascii_lowercase();
        if lower == "sha256sums" || lower == "sha256sums.txt" || lower == "checksums.txt" {
            Some(a.browser_download_url.clone())
        } else {
            None
        }
    })
}

fn parse_expected_sha256(checksum_text: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.to_ascii_lowercase();
    let mut single_bare: Option<String> = None;
    let mut line_count = 0usize;
    for raw_line in checksum_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        line_count += 1;
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        if let Some(file_part) = parts.next() {
            let clean = file_part.trim_start_matches('*').to_ascii_lowercase();
            let base = clean.rsplit(['/', '\\']).next().unwrap_or(&clean);
            if base == target {
                return Some(hash.to_ascii_lowercase());
            }
        } else {
            single_bare = Some(hash.to_ascii_lowercase());
        }
    }
    if line_count == 1 {
        single_bare
    } else {
        None
    }
}

/// Pure-Rust FIPS 180-4 SHA-256 digest returned as lowercase hex.
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = Vec::with_capacity((data.len() + 9 + 63) & !63);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let (chunks, _) = padded.as_chunks::<64>();
    for chunk in chunks {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    let mut out = String::with_capacity(64);
    for word in h {
        use std::fmt::Write;
        let _ = write!(&mut out, "{word:08x}");
    }
    out
}

/// Downloads the release asset into a temporary staging folder.
pub fn download_and_stage(release: &ReleaseInfo) -> Result<StagedUpdate> {
    let url = release
        .download_url
        .as_deref()
        .ok_or_else(|| anyhow!("la release {} no incluye binario para Windows", release.tag))?;
    let name = release
        .asset_name
        .as_deref()
        .unwrap_or("StreamHub-update.exe");

    let stage_dir = std::env::temp_dir().join("StreamHub-update");
    let _ = fs::remove_dir_all(&stage_dir);
    fs::create_dir_all(&stage_dir).context("could not create update staging directory")?;

    let http = Client::builder()
        .user_agent(format!("StreamHub/{CURRENT_VERSION}"))
        .timeout(Duration::from_secs(180))
        .build()
        .context("could not create download HTTP client")?;

    let resp = http
        .get(url)
        .send()
        .with_context(|| format!("failed to download {name}"))?;
    if !resp.status().is_success() {
        bail!("descarga fallida ({})", resp.status());
    }
    let bytes = resp.bytes().context("failed reading update payload")?;
    if bytes.is_empty() {
        bail!("el archivo descargado está vacío");
    }

    if let Some(checksum_url) = release.checksum_url.as_deref() {
        let sum_resp = http
            .get(checksum_url)
            .send()
            .context("failed to download release checksum")?;
        if !sum_resp.status().is_success() {
            bail!("no se pudo descargar el checksum SHA-256 ({})", sum_resp.status());
        }
        let sum_text = sum_resp.text().context("failed reading checksum file")?;
        let expected = parse_expected_sha256(&sum_text, name)
            .ok_or_else(|| anyhow!("no se encontró el hash SHA-256 para {name}"))?;
        let actual = sha256_hex(&bytes);
        if actual != expected {
            bail!("verificación SHA-256 fallida para {name} (esperado {expected}, obtenido {actual})");
        }
    }

    let safe_name: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let file_path = stage_dir.join(&safe_name);
    fs::write(&file_path, &bytes).context("could not save downloaded update")?;

    let kind = release
        .asset_kind
        .or_else(|| classify_asset(&safe_name))
        .unwrap_or(UpdateAssetKind::StandaloneExe);

    Ok(StagedUpdate {
        kind,
        file_path,
        version_label: release.version_label.clone(),
    })
}

/// Spawns a detached helper process that waits for the current instance to exit,
/// replaces the executable (and `libmpv-2.dll` if bundled), and relaunches StreamHub.
pub fn apply_and_restart(staged: &StagedUpdate) -> Result<()> {
    let current_exe = std::env::current_exe().context("could not resolve current executable")?;
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| anyhow!("current executable has no parent directory"))?;
    let stage_dir = staged
        .file_path
        .parent()
        .ok_or_else(|| anyhow!("staged file has no parent directory"))?;
    let pid = std::process::id();

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let script_path = stage_dir.join("apply_update.ps1");
        let ps_escape = |p: &std::path::Path| p.to_string_lossy().replace('\'', "''");
        let exe_str = ps_escape(&current_exe);
        let dir_str = ps_escape(exe_dir);
        let file_str = ps_escape(&staged.file_path);
        let stage_str = ps_escape(stage_dir);
        let exe_name = current_exe
            .file_name()
            .map(|n| n.to_string_lossy().replace('\'', "''"))
            .unwrap_or_else(|| "StreamHub.exe".to_string());

        let script = match staged.kind {
            UpdateAssetKind::Installer => {
                // Run the Inno Setup installer silently in-place so binaries, DLLs,
                // shortcuts, and the Windows Installed Apps version stay in sync.
                // `dir_str` is already single-quote escaped for PowerShell.
                let dir_arg_escaped = format!("/DIR=\"{dir_str}\"");
                format!(
                    r#"$ErrorActionPreference = 'Stop'
try {{ Wait-Process -Id {pid} -Timeout 30 -ErrorAction SilentlyContinue }} catch {{}}
Start-Sleep -Milliseconds 450
$installerArgs = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', '/CLOSEAPPLICATIONS', '{dir_arg_escaped}')
$proc = Start-Process -FilePath '{file_str}' -ArgumentList $installerArgs -Wait -PassThru
Start-Sleep -Milliseconds 400
if (Test-Path -LiteralPath '{exe_str}') {{
    Start-Process -FilePath '{exe_str}' -WorkingDirectory '{dir_str}'
}}
Start-Sleep -Seconds 2
Remove-Item -LiteralPath '{stage_str}' -Recurse -Force -ErrorAction SilentlyContinue
"#
                )
            }
            UpdateAssetKind::Zip | UpdateAssetKind::StandaloneExe => {
                let replace_block = if staged.kind == UpdateAssetKind::Zip {
                    format!(
                        r#"$extractDir = Join-Path '{stage_str}' 'extracted'
if (Test-Path -LiteralPath $extractDir) {{ Remove-Item -LiteralPath $extractDir -Recurse -Force -ErrorAction SilentlyContinue }}
Expand-Archive -LiteralPath '{file_str}' -DestinationPath $extractDir -Force
$newExe = Get-ChildItem -LiteralPath $extractDir -Recurse -Filter '*.exe' | Where-Object {{
    $_.Name -inotlike '*setup*' -and $_.Name -inotlike '*installer*'
}} | Sort-Object {{
    if ($_.Name -ieq '{exe_name}') {{ 0 }}
    elseif ($_.Name -ilike '*streamhub*') {{ 1 }}
    else {{ 2 }}
}} | Select-Object -First 1
if ($null -eq $newExe) {{ throw 'No .exe found in release archive' }}
Copy-Item -LiteralPath $newExe.FullName -Destination '{exe_str}' -Force
$newDll = Get-ChildItem -LiteralPath $extractDir -Recurse -Filter 'libmpv-2.dll' | Select-Object -First 1
if ($null -ne $newDll) {{
    Copy-Item -LiteralPath $newDll.FullName -Destination (Join-Path '{dir_str}' 'libmpv-2.dll') -Force
}}
$newTools = Get-ChildItem -LiteralPath $extractDir -Recurse -Directory -Filter 'tools' | Select-Object -First 1
if ($null -ne $newTools) {{
    $destTools = Join-Path '{dir_str}' 'tools'
    if (Test-Path -LiteralPath $destTools) {{
        Remove-Item -LiteralPath $destTools -Recurse -Force -ErrorAction SilentlyContinue
    }}
    Copy-Item -LiteralPath $newTools.FullName -Destination $destTools -Recurse -Force
}}"#
                    )
                } else {
                    format!("Copy-Item -LiteralPath '{file_str}' -Destination '{exe_str}' -Force")
                };

                format!(
                    r#"$ErrorActionPreference = 'Stop'
try {{ Wait-Process -Id {pid} -Timeout 30 -ErrorAction SilentlyContinue }} catch {{}}
Start-Sleep -Milliseconds 450
$replaced = $false
$lastErr = ''
for ($i = 0; $i -lt 10; $i++) {{
    try {{
        {replace_block}
        $replaced = $true
        break
    }} catch {{
        $lastErr = $_.Exception.Message
        Start-Sleep -Milliseconds 500
    }}
}}
if (-not $replaced) {{
    $errLog = Join-Path $env:TEMP 'StreamHub-update-error.log'
    Set-Content -LiteralPath $errLog -Value "Update failed after 10 attempts: $lastErr" -Encoding UTF8 -ErrorAction SilentlyContinue
}}
Start-Process -FilePath '{exe_str}' -WorkingDirectory '{dir_str}'
Start-Sleep -Seconds 2
Remove-Item -LiteralPath '{stage_str}' -Recurse -Force -ErrorAction SilentlyContinue
"#
                )
            }
        };

        fs::write(&script_path, script).context("could not write updater script")?;

        Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
            ])
            .arg(&script_path)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .context("could not launch updater helper")?;

        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = (current_exe, exe_dir, stage_dir, pid);
        bail!("la actualización automática binaria solo está implementada para Windows")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_two_and_three_part_versions() {
        assert_eq!(parse_version("1.0"), Some((1, 0, 0)));
        assert_eq!(parse_version("v1.0"), Some((1, 0, 0)));
        assert_eq!(parse_version("v1.2"), Some((1, 2, 0)));
        assert_eq!(parse_version("1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("v2.0.1-beta"), Some((2, 0, 1)));
    }

    #[test]
    fn compares_versions_correctly() {
        assert!(!is_newer("v1.0", "1.0.0"));
        assert!(is_newer("v1.1", "1.0.0"));
        assert!(is_newer("1.2", "1.1.0"));
        assert!(is_newer("v1.0.1", "1.0.0"));
        assert!(!is_newer("v0.9", "1.0.0"));
    }

    #[test]
    fn formats_display_versions() {
        assert_eq!(display_version("1.0.0"), "v1.0");
        assert_eq!(display_version("v1.3"), "v1.3");
        assert_eq!(display_version("1.3.2"), "v1.3.2");
    }

    #[test]
    fn selects_installer_when_installed_and_zip_when_portable() {
        let assets = vec![
            GithubAsset {
                name: "StreamHub-v1.1-windows-x64.zip".to_string(),
                browser_download_url: "https://example.com/app.zip".to_string(),
            },
            GithubAsset {
                name: "StreamHub-Setup-v1.1.exe".to_string(),
                browser_download_url: "https://example.com/setup.exe".to_string(),
            },
        ];

        let (installed_asset, installed_kind) =
            select_windows_asset_for_mode(&assets, true).expect("installed asset");
        assert_eq!(installed_asset.name, "StreamHub-Setup-v1.1.exe");
        assert_eq!(installed_kind, UpdateAssetKind::Installer);

        let (portable_asset, portable_kind) =
            select_windows_asset_for_mode(&assets, false).expect("portable asset");
        assert_eq!(portable_asset.name, "StreamHub-v1.1-windows-x64.zip");
        assert_eq!(portable_kind, UpdateAssetKind::Zip);
    }

    #[test]
    fn computes_sha256_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parses_sha256_checksum_formats() {
        let multi = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  StreamHub-v1.1-windows-x64.zip\n";
        assert_eq!(
            parse_expected_sha256(multi, "StreamHub-v1.1-windows-x64.zip").as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        let bare = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD\n";
        assert_eq!(
            parse_expected_sha256(bare, "any.exe").as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
    }
}
