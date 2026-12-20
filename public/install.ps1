# Instalador de drop CLI para Windows (PowerShell)
# Uso: irm https://drop.oloxx.dev/install.ps1 | iex
$ErrorActionPreference = "Stop"

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
} catch {
    # PowerShell 7+ ya usa TLS 1.2/1.3 por defecto.
}

$repo = "Oloxx/drop"
$publicKey = "RWQqNnfqvCrj+eavJ9njz2vCoHaC8YnLqjsvNBMndz3hBroQLpou7+Kp"
$headers = @{ "User-Agent" = "drop-installer-ps1" }

function Assert-ValidSemver([string]$ver) {
    if ([string]::IsNullOrWhiteSpace($ver) -or $ver.Contains("..") -or $ver -notmatch '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$') {
        throw "Versión de release inválida: '$ver'."
    }
}

function Get-LatestVersion {
    if ($env:DROP_VERSION -and $env:DROP_VERSION.Trim() -ne "") {
        $v = $env:DROP_VERSION.Trim().TrimStart("v", "V")
        Assert-ValidSemver $v
        return $v
    }
    # Primero consultamos la redireccion de GitHub Releases (sin rate-limit de la API REST).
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
        # Respaldo: GitHub REST API
    }
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers $headers -TimeoutSec 15
    if (-not $rel.tag_name) {
        throw "No se pudo determinar la última versión de drop desde GitHub."
    }
    $v = $rel.tag_name.ToString().TrimStart("v", "V")
    Assert-ValidSemver $v
    return $v
}

$tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("drop-install-" + [System.Guid]::NewGuid().ToString("N"))
if (Test-Path -LiteralPath $tmpDir) {
    throw "El directorio temporal ya existía: $tmpDir"
}
New-Item -ItemType Directory -Path $tmpDir | Out-Null

try {
    Write-Host ""
    Write-Host "  Buscando última versión de drop..." -ForegroundColor DarkGray
    $version = Get-LatestVersion
    Assert-ValidSemver $version
    $tag = "v$version"
    $asset = "drop-$tag-windows-x64.exe"
    $baseUrl = "https://github.com/$repo/releases/download/$tag"

    $tmpExe = Join-Path $tmpDir $asset
    $tmpSums = Join-Path $tmpDir "SHA256SUMS"
    $tmpSig = Join-Path $tmpDir "SHA256SUMS.minisig"

    Write-Host "  Descargando $asset..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri "$baseUrl/$asset" -OutFile $tmpExe -Headers $headers -UseBasicParsing
    Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS" -OutFile $tmpSums -Headers $headers -UseBasicParsing

    $minisignCmd = Get-Command minisign -ErrorAction SilentlyContinue
    if ($minisignCmd) {
        Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS.minisig" -OutFile $tmpSig -Headers $headers -UseBasicParsing
        & $minisignCmd.Source -V -m $tmpSums -x $tmpSig -P $publicKey | Out-Null
        if ($LASTEXITCODE -ne 0) {
            throw "La firma Minisign de SHA256SUMS NO es válida."
        }
        Write-Host "  ✔ Firma verificada (Minisign)." -ForegroundColor Green
    } elseif ($env:DROP_REQUIRE_SIG -eq "1") {
        throw "DROP_REQUIRE_SIG=1 exige 'minisign' instalado para verificar la firma Ed25519."
    } else {
        Write-Host "  Aviso: 'minisign' no está instalado; comprobando solo SHA-256 (usa 'winget install Oloxx.drop' o instala minisign para verificar la firma Ed25519)." -ForegroundColor DarkYellow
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
        throw "No se encontró el hash de $asset en SHA256SUMS."
    }

    $actual = (Get-FileHash -Path $tmpExe -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        throw "SHA-256 no coincide para $asset (esperado $($expected.Substring(0,12)), recibido $($actual.Substring(0,12)))."
    }
    Write-Host "  ✔ SHA-256 verificado ($($actual.Substring(0,12)))." -ForegroundColor Green

    & $tmpExe install
    if ($LASTEXITCODE -ne 0) {
        throw "Error instalando drop (código $LASTEXITCODE)."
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
