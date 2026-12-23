$ErrorActionPreference = "Stop"

$binDir = "$HOME\.local\bin"
if (-not (Test-Path $binDir)) {
    New-Item -ItemType Directory -Path $binDir -Force | Out-Null
}

$sourceExe = Join-Path $PSScriptRoot "..\cli\target\release\drop.exe"
if (-not (Test-Path $sourceExe)) {
    $sourceExe = (Get-ChildItem (Join-Path $PSScriptRoot "..\dist\drop*windows-x64.exe") -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
}
if (-not $sourceExe -or -not (Test-Path $sourceExe)) {
    Write-Host "Building Windows Rust binary first..." -ForegroundColor Cyan
    cargo build --release --manifest-path (Join-Path $PSScriptRoot "..\cli\Cargo.toml")
    $sourceExe = Join-Path $PSScriptRoot "..\cli\target\release\drop.exe"
}

$destExe = Join-Path $binDir "drop.exe"
Copy-Item $sourceExe $destExe -Force

$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*$binDir*") {
    $newPath = "$userPath;$binDir"
    [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
    Write-Host "[+] Added $binDir to user PATH." -ForegroundColor Green
}

Write-Host "`n[OK] Drop CLI installed globally!" -ForegroundColor Green
Write-Host "Location: $destExe" -ForegroundColor DarkGray
Write-Host "You can now run drop directly from any terminal:" -ForegroundColor Cyan
Write-Host "  drop send <file>" -ForegroundColor Yellow
Write-Host "  drop recv <code>`n" -ForegroundColor Yellow
