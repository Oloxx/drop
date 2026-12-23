@echo off
setlocal EnableExtensions EnableDelayedExpansion

REM drop CLI installer for Windows (CMD)
REM Usage: curl -fsSL https://drop.oloxx.dev/install.cmd -o "%TEMP%\drop-install.cmd" && "%TEMP%\drop-install.cmd" && del "%TEMP%\drop-install.cmd"

set "REPO=Oloxx/drop"
set "PUBLIC_KEY=RWQqNnfqvCrj+eavJ9njz2vCoHaC8YnLqjsvNBMndz3hBroQLpou7+Kp"

where curl.exe >nul 2>&1
if errorlevel 1 (
    echo.
    echo   Error: curl.exe is not available on this system.
    echo   Download the binary manually at: https://github.com/%REPO%/releases/latest
    echo.
    exit /b 1
)

echo.
echo   Checking for the latest drop release...

set "TAG="
if defined DROP_VERSION (
    set "VER=!DROP_VERSION: =!"
    if not "!VER!"=="" (
        if /i "!VER:~0,1!"=="v" (
            set "TAG=v!VER:~1!"
        ) else (
            set "TAG=v!VER!"
        )
    )
)

if not defined TAG (
    for /f "usebackq delims=" %%U in (`curl.exe -fsSI -o nul -w "%%{redirect_url}" "https://github.com/%REPO%/releases/latest"`) do (
        set "REDIRECT_URL=%%U"
    )
    if defined REDIRECT_URL (
        set "PREFIX=https://github.com/%REPO%/releases/tag/"
        if /i "!REDIRECT_URL:~0,43!"=="!PREFIX!" (
            set "TAG=!REDIRECT_URL:~43!"
        )
    )
)

if not defined TAG (
    echo   Error: could not determine the latest drop release.
    echo.
    exit /b 1
)

REM Create an exclusive temporary directory (fail if it already exists)
set "TMP_DIR="
for /l %%I in (1,1,10) do (
    if not defined TMP_DIR (
        set "CAND=%TEMP%\drop-install-!RANDOM!!RANDOM!!RANDOM!"
        mkdir "!CAND!" >nul 2>&1 && set "TMP_DIR=!CAND!"
    )
)
if not defined TMP_DIR (
    echo   Error: could not create a secure temporary directory.
    exit /b 1
)

REM Validate TAG from a temp file (no pipe, avoiding cmd.exe subshell & metacharacter execution)
set "TMP_TAG=!TMP_DIR!\tag.txt"
> "!TMP_TAG!" echo(!TAG!
findstr /R /C:"\.\." "!TMP_TAG!" >nul 2>&1
if not errorlevel 1 (
    echo   Error: invalid release version.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)
set "TAG_VALID="
findstr /R /C:"^v[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*$" "!TMP_TAG!" >nul 2>&1 && set "TAG_VALID=1"
if not defined TAG_VALID (
    findstr /R /C:"^v[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*-[0-9a-zA-Z.-][0-9a-zA-Z.-]*$" "!TMP_TAG!" >nul 2>&1 && set "TAG_VALID=1"
)
del /q "!TMP_TAG!" >nul 2>&1
if not defined TAG_VALID (
    echo   Error: invalid release version.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)

set "ASSET=drop-!TAG!-windows-x64.exe"
set "BASE_URL=https://github.com/%REPO%/releases/download/!TAG!"

set "TMP_EXE=!TMP_DIR!\!ASSET!"
set "TMP_SUMS=!TMP_DIR!\SHA256SUMS"
set "TMP_SIG=!TMP_DIR!\SHA256SUMS.minisig"

echo   Downloading !ASSET!...
curl.exe -fsSL "!BASE_URL!/!ASSET!" -o "!TMP_EXE!"
if errorlevel 1 (
    echo   Error: could not download !ASSET!.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)

curl.exe -fsSL "!BASE_URL!/SHA256SUMS" -o "!TMP_SUMS!"
if errorlevel 1 (
    echo   Error: could not download SHA256SUMS.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)

where minisign >nul 2>&1
if not errorlevel 1 (
    curl.exe -fsSL "!BASE_URL!/SHA256SUMS.minisig" -o "!TMP_SIG!"
    if errorlevel 1 (
        echo   Error: could not download SHA256SUMS.minisig.
        rmdir /s /q "!TMP_DIR!" >nul 2>&1
        exit /b 1
    )
    minisign -V -m "!TMP_SUMS!" -x "!TMP_SIG!" -P "!PUBLIC_KEY!" >nul 2>&1
    if errorlevel 1 (
        echo   Error: Minisign signature of SHA256SUMS is INVALID.
        rmdir /s /q "!TMP_DIR!" >nul 2>&1
        exit /b 1
    )
    echo   [OK] Signature verified ^(Minisign^).
) else if "!DROP_REQUIRE_SIG!"=="1" (
    echo   Error: DROP_REQUIRE_SIG=1 requires minisign to verify the Ed25519 signature.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
) else (
    echo   Warning: minisign is not installed; verifying SHA-256 only ^(use winget or install minisign for Ed25519 signature verification^).
)

set "EXPECTED="
set "TMP_MATCH=!TMP_DIR!\match.txt"
findstr /I /R /C:"^[0-9a-f][0-9a-f]* [ *]*!ASSET!$" /C:"^[0-9a-f][0-9a-f]* [ *]*\./!ASSET!$" "!TMP_SUMS!" > "!TMP_MATCH!" 2>nul
for /f "usebackq tokens=1" %%H in ("!TMP_MATCH!") do (
    if not defined EXPECTED set "EXPECTED=%%H"
)
del /q "!TMP_MATCH!" >nul 2>&1

if not defined EXPECTED (
    echo   Error: hash for !ASSET! not found in SHA256SUMS.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)
if not "!EXPECTED:~64,1!"=="" (
    echo   Error: invalid SHA-256 hash in SHA256SUMS.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)
if "!EXPECTED:~63,1!"=="" (
    echo   Error: invalid SHA-256 hash in SHA256SUMS.
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)

set "ACTUAL="
set "LINE_NUM=0"
for /f "usebackq delims=" %%L in (`certutil -hashfile "!TMP_EXE!" SHA256`) do (
    set /a LINE_NUM+=1
    if !LINE_NUM!==2 (
        set "ACTUAL=%%L"
        set "ACTUAL=!ACTUAL: =!"
    )
)

if /i not "!ACTUAL!"=="!EXPECTED!" (
    echo   Error: SHA-256 mismatch for !ASSET!.
    echo     Expected: !EXPECTED!
    echo     Got:      !ACTUAL!
    rmdir /s /q "!TMP_DIR!" >nul 2>&1
    exit /b 1
)

echo   [OK] SHA-256 verified ^(!ACTUAL:~0,12!^).

"!TMP_EXE!" install
set "EXIT_CODE=!ERRORLEVEL!"

rmdir /s /q "!TMP_DIR!" >nul 2>&1
exit /b !EXIT_CODE!
