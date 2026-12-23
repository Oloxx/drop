# drop CLI installer for Windows (PowerShell)
# Usage: irm https://drop.oloxx.dev/install.ps1 | iex
$ErrorActionPreference = "Stop"

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
} catch {
    # PowerShell 7+ already uses TLS 1.2/1.3 by default.
}

$repo = "Oloxx/drop"
$publicKey = "RWQqNnfqvCrj+eavJ9njz2vCoHaC8YnLqjsvNBMndz3hBroQLpou7+Kp"
$headers = @{ "User-Agent" = "drop-installer-ps1" }

function Assert-ValidSemver([string]$ver) {
    if ([string]::IsNullOrWhiteSpace($ver) -or $ver.Contains("..") -or $ver -notmatch '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$') {
        throw "Invalid release version: '$ver'."
    }
}

function Get-LatestVersion {
    if ($env:DROP_VERSION -and $env:DROP_VERSION.Trim() -ne "") {
        $v = $env:DROP_VERSION.Trim().TrimStart("v", "V")
        Assert-ValidSemver $v
        return $v
    }
    # First check the GitHub Releases redirect (avoids REST API rate limits).
    try {
        $req = [System.Net.HttpWebRequest]::Create("https://github.com/$repo/releases/latest")
        $req.Method = "HEAD"
        $req.UserAgent = "drop-installer-ps1"
        $req.AllowAutoRedirect = $false
        $req.Timeout = 15000
        try {
            $resp = $req.GetResponse()
            $loc = $resp.Headers["Location"]
            $resp.Close()
        } catch [System.Net.WebException] {
            $loc = if ($_.Exception.Response) { $_.Exception.Response.Headers["Location"] } else { $null }
            if ($_.Exception.Response) { $_.Exception.Response.Close() }
        }
        if ($loc -and $loc -match "^https://github\.com/$([regex]::Escape($repo))/releases/tag/v([^/?#]+)$") {
            $v = $Matches[1]
            Assert-ValidSemver $v
            return $v
        }
    } catch {
        # Fallback: GitHub REST API
    }
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers $headers -TimeoutSec 15
    if (-not $rel.tag_name) {
        throw "Could not determine the latest drop release from GitHub."
    }
    $v = $rel.tag_name.ToString().TrimStart("v", "V")
    Assert-ValidSemver $v
    return $v
}

$tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("drop-install-" + [System.Guid]::NewGuid().ToString("N"))
if (Test-Path -LiteralPath $tmpDir) {
    throw "Temporary directory already existed: $tmpDir"
}
New-Item -ItemType Directory -Path $tmpDir | Out-Null

try {
    Write-Host ""
    Write-Host "  Checking for the latest drop release..." -ForegroundColor DarkGray
    $version = Get-LatestVersion
    Assert-ValidSemver $version
    $tag = "v$version"
    $asset = "drop-$tag-windows-x64.exe"
    $baseUrl = "https://github.com/$repo/releases/download/$tag"

    $tmpExe = Join-Path $tmpDir $asset
    $tmpSums = Join-Path $tmpDir "SHA256SUMS"
    $tmpSig = Join-Path $tmpDir "SHA256SUMS.minisig"

    Write-Host "  Downloading $asset..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri "$baseUrl/$asset" -OutFile $tmpExe -Headers $headers -UseBasicParsing
    Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS" -OutFile $tmpSums -Headers $headers -UseBasicParsing

    $minisignCmd = Get-Command minisign -ErrorAction SilentlyContinue
    if ($minisignCmd) {
        Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS.minisig" -OutFile $tmpSig -Headers $headers -UseBasicParsing
        & $minisignCmd.Source -V -m $tmpSums -x $tmpSig -P $publicKey | Out-Null
        if ($LASTEXITCODE -ne 0) {
            throw "Minisign signature of SHA256SUMS is INVALID."
        }
        Write-Host "  ✔ Signature verified (Minisign)." -ForegroundColor Green
    } elseif ($env:DROP_REQUIRE_SIG -eq "1") {
        throw "DROP_REQUIRE_SIG=1 requires 'minisign' to verify the Ed25519 signature."
    } else {
        Write-Host "  Warning: 'minisign' is not installed; verifying SHA-256 only (use 'winget install Oloxx.drop' or install minisign to enforce Ed25519 signature verification)." -ForegroundColor DarkYellow
    }

    $expected = $null
    foreach ($line in Get-Content $tmpSums) {
        $trimmed = $line.Trim()
        if ($trimmed -match "^([0-9a-fA-F]{64})\s+\*?(\./)?(.+)$") {
            $name = $Matches[3].Trim()
            if ($name -eq $asset) {
                $expected = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }
    if (-not $expected) {
        throw "Hash for $asset not found in SHA256SUMS."
    }

    $actual = (Get-FileHash -Path $tmpExe -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        throw "SHA-256 mismatch for $asset (expected $($expected.Substring(0,12)), got $($actual.Substring(0,12)))."
    }
    Write-Host "  ✔ SHA-256 verified ($($actual.Substring(0,12)))." -ForegroundColor Green

    & $tmpExe install
    if ($LASTEXITCODE -ne 0) {
        throw "Error installing drop (exit code $LASTEXITCODE)."
    }

    $installDir = if ($env:DROP_INSTALL_DIR -and $env:DROP_INSTALL_DIR.Trim() -ne "") {
        $env:DROP_INSTALL_DIR.Trim()
    } else {
        Join-Path $env:LOCALAPPDATA "Programs\drop"
    }
    if (-not (($env:Path -split ";") | Where-Object { $_.TrimEnd("\") -ieq $installDir.TrimEnd("\") })) {
        $env:Path = "$env:Path;$installDir"
    }
} finally {
    Remove-Item -Path $tmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
