# Drop Security Audit Checklist

Domain-specific checklist for auditing every attack surface in `drop`.

---

## 1. Signaling Servers & Deployment (`server/index.js`, `cli/src/commands/serve.rs`, `Caddyfile`, `Dockerfile`, `docker-compose.yml`)

- [ ] **JSON & type validation:** Confirm non-object JSON payloads (`null`, arrays, primitives) and objects with hostile `toString`/`valueOf` cannot throw uncaught exceptions or crash Node.js.
- [ ] **Room brute-force limits (`JOIN_FAIL_MAX`):** Verify per-IP failure limits are checked *before* room lookup and are **not** reset by joining a valid room (preventing self-room reset bypass).
- [ ] **Guest-to-guest isolation:** Confirm `signal` messages with `to` from a guest are rejected unless explicitly authorized by the host (`relay-allow`), revoked on `relay-revoke` and disconnect, and cannot cross rooms.
- [ ] **Guest ID unpredictability & integer safety:** Verify `guestId` is non-sequential/random per room and numeric fields (`to`, `guestId`) reject negative, non-integer, or `u32`-overflowing values (no wrap-around to `0`).
- [ ] **Rate limits, backpressure & DoS:** Check connection caps, binary relay flood protection (including pre-auth binary frames), outbound queue caps in both `server/index.js` and `serve.rs`, and `hangUp: true` on `BURNED`/`EXPIRED`.
- [ ] **Custom HTTP parser (`serve.rs`):** Check for request smuggling / CL.0 desync (`Content-Length` / `Transfer-Encoding` on `GET`/`HEAD`), path traversal in URL decoding, header size limits, and idle timeouts.
- [ ] **Origin & Proxy trust:** Check `DROP_ALLOWED_ORIGINS` / `DEFAULT_ORIGINS` (no unintended `localhost` or foreign domain trust in production), `DROP_TRUST_PROXY` right-to-left `X-Forwarded-For` parsing, and `Caddyfile` header overwrite.
- [ ] **HTTP headers & endpoints:** Verify CSP, `nosniff`, `Referrer-Policy`, `Permissions-Policy`, HSTS (Caddy), `Cache-Control: no-store` on dynamic routes, `/healthz` exposure, and `/config` TURN TTL / rate limits.
- [ ] **Container & `coturn` hardening:** Verify non-root `USER node`, `.dockerignore` excludes `.env`, `coturn` `--denied-peer-ip` covers IPv4/IPv6/IPv4-mapped/loopback/metadata/multicast, plus `--user-quota`, `--total-quota`, and `--max-bps`.

---

## 2. Web Client & Service Worker (`public/app.js`, `public/speed.js`, `public/sw.js`, `public/shared/zip.js`)

- [ ] **WebRTC chain trust boundary:** Confirm non-host peers (`peerId !== 0`) can NEVER trigger host control frames (`challenge`, `manifest`, `relay`, `upstream`, `verify`, `orphaned`, `unrelay`), unsolicited SDP offers from unauthorized `from` IDs are ignored, and chained file hashes are verified against authoritative host-delivered SHA-256 (`verify`).
- [ ] **AEAD envelope enforcement (`cli-sealed`):** Confirm `cli-manifest`, `cli-start`, `cli-end`, and `cli-done` are accepted **only** after `unsealFrame()` succeeds (never plaintext in `routeSignal`), all `cli-*` signals on the receiver require `from === 0`, and duplicate `cli-offer` cannot trigger repeated `scrypt` DoS.
- [ ] **Fail-closed SHA-256 verification:** Verify missing, empty, or malformed `sha256` in `end` / `cli-end` ALWAYS fails integrity verification and uses constant-time comparison (`timingSafeEqualStr`).
- [ ] **DOM & Download safety:** Audit every `innerHTML` usage (static templates only; untrusted strings via `.textContent`), `safeName()` / `zip.js` `sanitizeZipPath()` (slashes, backslashes, `..`, control chars, Unicode BiDi, Windows device names), and MIME forcing (`application/octet-stream`) in both `sw.js` and `memorySink`.
- [ ] **Secret exposure:** Check `window.__drop`, URL fragment handling, console logs, and `localStorage` for unintended secret leakage.

---

## 3. Cryptography & Wire Protocol (`cli/src/crypto.rs`, `cli/src/transfer.rs`, `public/shared/*`)

- [ ] **KDF & parameters parity:** Verify `scrypt(N=32768, r=8, p=1, dkLen=32)` and domain-separated salt (`drop-code-v2|<roomId>`) match identically between Rust and JS.
- [ ] **AEAD framing:** Verify fresh CSPRNG 96-bit nonces per frame, 128-bit tags, and strict rejection of truncated/tampered packets before any plaintext use.
- [ ] **Constant-time comparisons:** Verify proofs (`cli-proof`, `proof`) and digests use `subtle::ConstantTimeEq` / `timingSafeEqualStr`.
- [ ] **Proof binding & authentication:** Check `drop speed` relay mode authentication, Web↔Web `proof` strength and DTLS binding, and guest→host relay control frame authentication.
- [ ] **Pre-authentication resource limits:** Verify `MAX_FRAME_LEN` on TCP and concurrent listener caps prevent unauthenticated memory exhaustion before decryption.

---

## 4. CLI Filesystem Safety, Execution & Terminal Output (`cli/src/transfer.rs`, `cli/src/commands/*`, `cli/src/ui.rs`)

- [ ] **Path traversal & Windows edge cases:** Verify `output_dir` is canonicalized (never empty lexical root from `.`), `safe_output_path` rejects `..`, absolute paths, drive-relative paths (`C:..`, `D:foo`), NTFS ADS (`:`), NUL/control chars, and Windows reserved device names.
- [ ] **Symlink safety:** Check `reserve_output_path` / `open_file_sink` against pre-existing symlink parent directories inside `output_dir`, TOCTOU races (`O_NOFOLLOW` / `create_new`), and `walk_folder` symlink skipping.
- [ ] **Temporary files & permissions:** Check `drop recv --stdout` temp directory/file permissions (`0o700`/`0o600` on Unix) and cleanup on `Ctrl+C`/panic; check `install.rs` and `update.rs` temp file creation (`create_new` + random suffix, not predictable PID).
- [ ] **Command/shell injection:** Audit all `Command::new` invocations (`uninstall.rs` Windows `cmd /C`, `send.rs` Linux clipboard helpers, `natpmp.rs` `route`) and shell RC file edits (`install.rs` `ensure_path_in_posix_rc`).
- [ ] **Terminal injection:** Check whether remote filenames, paths, IPs, or error messages can inject ANSI/OSC escape sequences or Unicode BiDi overrides into terminal output.

---

## 5. LAN Discovery & NAT Traversal (`cli/src/discovery.rs`, `cli/src/mdns.rs`, `cli/src/stun.rs`, `cli/src/upnp.rs`, `cli/src/natpmp.rs`)

- [ ] **UPnP / SSDP SSRF & injection:** Verify `LOCATION` and resolved `controlURL` are restricted to `http`, match the UDP responder's LAN IP (`rinfo.ip()`), disable HTTP redirects, bound XML body size, strictly validate `serviceType`, and prohibit CRLF injection in raw HTTP deletion (`send_delete_port_mapping_sync`).
- [ ] **Candidate IP probing (`recv.rs`, `speed.rs`):** Verify `cli-offer` / `cli-speed-offer` require `from == 0`, cap candidate IP counts, and avoid unintended internal/metadata port scanning.
- [ ] **mDNS / UDP broadcast:** Verify LAN packets never leak the 4 secret words (only truncated `sha256(roomId)`), check DNS pointer loop guards, and check unicast mDNS response rate-limiting/source validation.

---

## 6. Updater, `verify-web`, Installers & Release Scripts (`cli/src/commands/update.rs`, `cli/src/minisign.rs`, `cli/src/verifyweb.rs`, `public/install.*`, `scripts/*`)

- [ ] **Minisign verification:** Verify `verify_signature` checks algorithm (`Ed`), `key_id`, primary signature, and global signature over `signature || trusted_comment` (preferring `verify_strict`).
- [ ] **Rollback protection (`drop update` & auto-update):** Verify the downloaded asset name is cryptographically bound to the `latest_clean` version checked by `is_newer_version` (preventing signed-old-release downgrade).
- [ ] **Token & memory safety (`update.rs`, `verifyweb.rs`):** Confirm `GITHUB_TOKEN` / `gh auth token` is only sent over HTTPS to official GitHub API hosts, and download sizes are bounded before verification.
- [ ] **Web verification (`verifyweb.rs`):** Confirm `verify-web` verifies commit ancestry against `main` (preventing bypass via unmerged GitHub fork PR commits or rollback to outdated commits).
- [ ] **Installers (`install.sh`, `install.ps1`, `install.cmd`):** Check strict semver validation on `TAG`/`DROP_VERSION`, Minisign signature verification, safe temp directory creation, and safe tarball extraction.

---

## 7. Dependencies & CI/CD (`package.json`, `cli/Cargo.lock`, `.github/workflows/*`)

- [ ] **Dependency advisories:** Run `npm audit --omit=dev --audit-level=moderate` and audit `cli/Cargo.lock` (`cargo-audit` / RustSec).
- [ ] **Workflow least privilege & pinning:** Verify `permissions` are minimal per job (no workflow-wide `contents: write`), third-party Actions and Docker base images are pinned by SHA digest, SSH deploy verifies host key `fingerprint`, and CI audits both Node and Rust dependencies.
