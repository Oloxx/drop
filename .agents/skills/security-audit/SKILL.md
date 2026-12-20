---
name: security-audit
description: >-
  Performs a structured, defense-focused security audit of the drop application
  (Node.js signaling server, Rust embedded `drop serve`, browser web client and
  Service Worker, shared JS/Rust cryptography, Rust CLI networking/NAT/storage,
  Minisign updater, install scripts, dependencies, and CI/CD). Use when the user
  asks for a security audit, threat-model verification, pre-release security
  review, or vulnerability assessment of this repository.
---

# Drop Security Audit

Run a methodical, evidence-based defensive security audit of `drop` against its
documented security guarantees in `SECURITY.md`, `docs/THREAT-MODEL.md`,
`docs/PROTOCOL.md`, and `docs/COMPATIBILITY.md`.

## Operating Rules

- **Defensive only:** Identify root causes, verify exact code paths and line
  numbers, explain theoretical attack impact conceptually, and provide concrete
  remediations and regression tests. Never produce weaponized exploit scripts.
- **No unverified claims:** Every finding must cite exact file paths, line
  numbers, and verified behavior in the current working tree.
- **Check cross-layer parity:** `drop` implements mirrored logic across Node.js
  (`server/index.js`), Rust (`cli/src/commands/serve.rs`, `cli/src/`), and
  browser JS (`public/app.js`, `public/shared/`). Whenever you find a bug in one
  implementation, immediately check its counterpart in the other language.

## Audit Workflow

1. **Establish baseline guarantees**
   - Read `SECURITY.md`, `docs/THREAT-MODEL.md`, `docs/PROTOCOL.md`, and
     `docs/COMPATIBILITY.md`.
   - Identify every invariant that must hold (e.g., server never learns the 4
     words or plaintext bytes; unauthenticated room guessers cannot obtain
     filenames/data or inject files; manifest paths cannot escape destination
     dir; `drop update` rejects unsigned, tampered, or rolled-back releases).

2. **Audit all seven attack surfaces** using the detailed project checklist in
   [references/checklist.md](./references/checklist.md):
   - Surface 1: Signaling servers & HTTP/Proxy layer (`server/index.js`,
     `cli/src/commands/serve.rs`, `Caddyfile`, `Dockerfile`,
     `docker-compose.yml`).
   - Surface 2: Web client, Service Worker & shared JS modules (`public/app.js`,
     `public/speed.js`, `public/sw.js`, `public/shared/*`).
   - Surface 3: Cryptography & protocol state machines (`cli/src/crypto.rs`,
     `cli/src/transfer.rs`, `cli/src/signaling.rs`, `public/shared/e2ee.js`,
     `public/shared/scrypt.js`, `public/shared/sha256.js`, `public/shared/sas.js`).
   - Surface 4: CLI filesystem safety & command execution (`cli/src/transfer.rs`,
     `cli/src/commands/recv.rs`, `cli/src/commands/send.rs`,
     `cli/src/commands/install.rs`, `cli/src/commands/uninstall.rs`,
     `cli/src/config.rs`, `cli/src/ui.rs`).
   - Surface 5: LAN discovery & NAT traversal (`cli/src/discovery.rs`,
     `cli/src/mdns.rs`, `cli/src/stun.rs`, `cli/src/upnp.rs`, `cli/src/natpmp.rs`,
     `cli/src/commands/speed.rs`).
   - Surface 6: Supply chain, updater, installers & `verify-web`
     (`cli/src/commands/update.rs`, `cli/src/minisign.rs`, `cli/src/verifyweb.rs`,
     `public/install.*`, `scripts/*`).
   - Surface 7: Dependencies & CI/CD (`package.json`, `package-lock.json`,
     `cli/Cargo.toml`, `cli/Cargo.lock`, `.github/workflows/*`).

3. **Run automated dependency & static checks**
   - Production npm audit (matches CI gate):
     `npm audit --omit=dev --audit-level=moderate`
   - Verify production dependency count remains minimal (`package.json`).
   - Rust lints & tests:
     `cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings`
     `cargo test --manifest-path cli/Cargo.toml`
   - If `cargo-audit` is installed, run `cargo audit --file cli/Cargo.lock`;
     otherwise inspect security-critical crate versions in `cli/Cargo.lock`
     (`rustls`, `rustls-webpki`, `ring`, `tungstenite`, `tokio-tungstenite`,
     `reqwest`, `hyper`, `tar`, `ed25519-dalek`, `aes-gcm`, `scrypt`).

4. **Produce the audit report**
   - Classify findings by severity (**Critical**, **High**, **Medium**, **Low**)
     based on impact against `docs/THREAT-MODEL.md`.
   - Include a brief **Strengths** section noting existing controls that must
     not regress.
   - Group remediations into **P0** (immediate/blocking), **P1** (next CLI/web
     release), and **P2** (defense-in-depth / protocol evolution).
   - For extensive reports, write a structured markdown artifact and highlight
     decisions requiring user input.

5. **Verification after applying fixes**
   - Add regression tests for every fixed vulnerability in `test/` and/or
     `cli/tests/`.
   - Rebuild the Rust CLI binary (`cargo build --release --manifest-path cli/Cargo.toml`)
     whenever `public/` or `cli/` changes (because `cli/build.rs` embeds
     `public/` into `drop serve`).
   - Confirm zero regressions with:
     - `npm audit --omit=dev --audit-level=moderate`
     - `cargo clippy --manifest-path cli/Cargo.toml --all-targets -- -D warnings`
     - `cargo test --manifest-path cli/Cargo.toml`
     - `npm test`
