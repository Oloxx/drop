#!/bin/sh
# drop CLI installer for macOS and Linux
# Usage: curl -fsSL https://drop.oloxx.dev/install.sh | sh
set -eu

REPO="Oloxx/drop"
PUBLIC_KEY="RWQqNnfqvCrj+eavJ9njz2vCoHaC8YnLqjsvNBMndz3hBroQLpou7+Kp"

need_cmd() {
    command -v "$1" >/dev/null 2>&1 || {
        echo "Error: '$1' is required to install drop." >&2
        exit 1
    }
}

need_cmd curl
need_cmd tar

OS_RAW="$(uname -s)"
ARCH_RAW="$(uname -m)"

case "$OS_RAW" in
    Darwin) OS="macos" ;;
    Linux)  OS="linux" ;;
    *)
        echo "Error: unsupported operating system ($OS_RAW)." >&2
        exit 1
        ;;
esac

case "$ARCH_RAW" in
    arm64|aarch64) ARCH="arm64" ;;
    x86_64|amd64)  ARCH="x64" ;;
    *)
        echo "Error: unsupported architecture ($ARCH_RAW)." >&2
        exit 1
        ;;
esac

if [ "$OS" = "macos" ] && [ "$ARCH" != "arm64" ]; then
    echo "Error: prebuilt macOS binaries are for Apple Silicon (arm64) only." >&2
    echo "You can build from source with: cargo build --release --manifest-path cli/Cargo.toml" >&2
    exit 1
fi

echo ""
echo "  Checking for the latest drop release..."

TAG=""
if [ -n "${DROP_VERSION:-}" ]; then
    case "$DROP_VERSION" in
        v*|V*) TAG="v${DROP_VERSION#?}" ;;
        *)     TAG="v$DROP_VERSION" ;;
    esac
else
    REDIRECT_URL="$(curl -fsSI -o /dev/null -w '%{redirect_url}' "https://github.com/$REPO/releases/latest" || true)"
    case "$REDIRECT_URL" in
        "https://github.com/$REPO/releases/tag/v"*) TAG="${REDIRECT_URL##*/}" ;;
    esac
fi

if [ -z "$TAG" ]; then
    echo "Error: could not determine the latest drop release." >&2
    exit 1
fi

case "$TAG" in
    *..*|*/*|*\\*)
        echo "Error: invalid release version." >&2
        exit 1
        ;;
esac
if ! printf '%s\n' "$TAG" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$'; then
    echo "Error: invalid release version." >&2
    exit 1
fi

BIN_NAME="drop-${TAG}-${OS}-${ARCH}"
ASSET="${BIN_NAME}.tar.gz"
BASE_URL="https://github.com/$REPO/releases/download/$TAG"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

echo "  Downloading ${ASSET}..."
curl -fsSL "$BASE_URL/$ASSET" -o "$TMP_DIR/$ASSET"
curl -fsSL "$BASE_URL/SHA256SUMS" -o "$TMP_DIR/SHA256SUMS"

if command -v minisign >/dev/null 2>&1; then
    curl -fsSL "$BASE_URL/SHA256SUMS.minisig" -o "$TMP_DIR/SHA256SUMS.minisig"
    if ! minisign -V -m "$TMP_DIR/SHA256SUMS" -x "$TMP_DIR/SHA256SUMS.minisig" -P "$PUBLIC_KEY" >/dev/null 2>&1; then
        echo "Error: Minisign signature of SHA256SUMS is INVALID." >&2
        exit 1
    fi
    echo "  ✔ Signature verified (Minisign)."
elif [ "${DROP_REQUIRE_SIG:-0}" = "1" ]; then
    echo "Error: DROP_REQUIRE_SIG=1 requires 'minisign' to verify the Ed25519 signature." >&2
    exit 1
else
    echo "  Warning: 'minisign' is not installed; verifying SHA-256 only (install minisign or set DROP_REQUIRE_SIG=1 to enforce Ed25519 signature verification)."
fi

EXPECTED="$(awk -v target="$ASSET" '
    {
        name = $2
        sub(/^\*/, "", name)
        sub(/^\.\//, "", name)
        if (name == target && tolower($1) ~ /^[0-9a-f]{64}$/) { print tolower($1); exit }
    }
' "$TMP_DIR/SHA256SUMS")"

if [ -z "$EXPECTED" ]; then
    echo "Error: no valid SHA-256 hash found for $ASSET in SHA256SUMS." >&2
    exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
    ACTUAL="$(sha256sum "$TMP_DIR/$ASSET" | awk '{print tolower($1)}')"
elif command -v shasum >/dev/null 2>&1; then
    ACTUAL="$(shasum -a 256 "$TMP_DIR/$ASSET" | awk '{print tolower($1)}')"
else
    echo "Error: neither sha256sum nor shasum was found to verify the download." >&2
    exit 1
fi

if [ "$ACTUAL" != "$EXPECTED" ]; then
    echo "Error: SHA-256 mismatch for $ASSET." >&2
    echo "  Expected: $EXPECTED" >&2
    echo "  Got:      $ACTUAL" >&2
    exit 1
fi

echo "  ✔ SHA-256 verified ($(printf '%.12s' "$ACTUAL"))."

# Check archive entries before extracting (prevents tar-slip / absolute paths)
ENTRIES="$(tar -tzf "$TMP_DIR/$ASSET")"
if printf '%s\n' "$ENTRIES" | grep -Eq '(^/|(^|/)\.\.(/|$))'; then
    echo "Error: archive $ASSET contains unsafe paths." >&2
    exit 1
fi
MEMBER="$(printf '%s\n' "$ENTRIES" | awk -v b="$BIN_NAME" '
    {
        clean = $0
        sub(/^\.\//, "", clean)
        if (clean == b || clean == "drop") { print $0; exit }
    }
')"
if [ -z "$MEMBER" ]; then
    echo "Error: expected binary ($BIN_NAME) not found inside $ASSET." >&2
    exit 1
fi

tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR" -- "$MEMBER"
BIN="$TMP_DIR/${MEMBER#./}"
if [ -L "$BIN" ] || [ ! -f "$BIN" ]; then
    echo "Error: extracted binary from $ASSET is not a safe regular file." >&2
    exit 1
fi

chmod +x "$BIN"
"$BIN" install
