# Drop Privacy Policy

**Last updated:** 2026-12-23

`drop` is an open-source, end-to-end encrypted (E2EE) peer-to-peer file transfer tool. It requires no accounts, collects no analytics or telemetry, and never receives your transfer secret, filenames, or plaintext file contents on any server.

Because peers must discover each other over the internet when they are not on the same LAN, certain transient network metadata is processed during a transfer. This document explains what data is processed, by whom, how long it is kept, and how you can self-host or avoid external servers entirely.

For cryptographic details and security guarantees, see [`docs/THREAT-MODEL.md`](./THREAT-MODEL.md).

---

## 1. What `drop` Does NOT Collect

- **No accounts or profiles:** no registration, email, username, or persistent device identifier.
- **No analytics, ads, or tracking:** no third-party tracking scripts, cookies, or usage telemetry in either the CLI or the web app.
- **No plaintext file data or filenames:** the four-word secret is generated locally and never sent to the signaling server. File manifests and contents are encrypted end-to-end (AES-256-GCM for CLI/relay paths, WebRTC DTLS for browser-to-browser transfers).

---

## 2. Network Metadata Processed During Use

### Signaling and Relay Server (default: `drop.oloxx.dev`)
When a transfer or speed test uses the default public server (rather than direct LAN discovery or a self-hosted server):
- **Connection metadata:** your IP address, timestamps, and connection/disconnection events, used to pair peers and enforce abuse/brute-force rate limits.
- **Room routing identifiers:** the public 4-digit room ID (or ephemeral 96-bit token for `/speed` links) and signaling payloads (WebRTC SDP/ICE candidates, `cli-offer`/`cli-proof` handshakes).
- **Encrypted relay traffic:** when a direct connection cannot be established and relay mode is used, the server forwards end-to-end encrypted ciphertext chunks without access to the decryption key. No transferred payload is ever written to disk.

### TURN Server (`coturn`)
When browser WebRTC peers cannot connect directly due to restrictive NATs or firewalls:
- The signaling server issues short-lived, HMAC-signed TURN credentials via `/config` (default TTL: 12 hours).
- The TURN server observes peer IP addresses, ports, packet timing, and byte counts while forwarding DTLS-encrypted WebRTC packets.

### Public STUN Servers
To discover your public reflexive IP/port for direct NAT traversal, `drop` may query public STUN servers configured in `/config` or client defaults (`stun.l.google.com:19302`, `stun1.l.google.com:19302`, `stun.cloudflare.com:3478`). STUN requests contain only network-layer IP/port binding probes and are subject to the respective STUN provider's privacy practices.

### Local Network Discovery (LAN)
When LAN discovery is enabled (default for CLI transfers unless `--relay` is set), `drop` broadcasts a truncated SHA-256 hash of the public 4-digit room ID and local TCP port via UDP (`42424`) and mDNS (`5353`) strictly within your local network segment. The four-word secret is never broadcast.

### Updates and Web Verification
Running `drop update` or `drop verify-web` contacts GitHub (`api.github.com` / `github.com`) to download signed releases (`SHA256SUMS` + `SHA256SUMS.minisig`) or verify served web files against the source repository. Those requests are subject to GitHub's Privacy Statement.

---

## 3. Logs and Retention

- **In-memory state only:** active rooms, peer sockets, and per-IP rate-limit counters exist strictly in volatile memory. Idle rooms are automatically purged after expiration (`DROP_ROOM_TTL_MS`, default 30 minutes), and rate-limit entries are purged after their 60-second window.
- **Operational logs:** the signaling server, reverse proxy (Caddy), and `coturn` write standard operational logs to container stdout/stderr (for example: timestamps, public 4-digit room IDs or 4-character prefixes for `/speed`, room open/close counts, and client IP addresses on rate-limited, rejected, or invalid-origin events). Logs never record the four-word secret, encryption keys, filenames, or file contents.
- **Retention & sharing:** operational container logs are ephemeral, rotated automatically, used solely for service reliability and abuse prevention, and are never sold or shared with third parties except as required by law.

---

## 4. Your Control and Self-Hosting

You can avoid the default public server completely:
- **LAN-only / direct transfers:** devices on the same LAN discover each other directly over TCP without relaying data through the internet. Use `--direct-only` to disallow fallback to the relay server.
- **Self-hosted server:** run your own signaling/web instance locally or on your own infrastructure with `drop serve` or Docker Compose, and point clients to it via `--server <url>`.

---

## 5. Contact

Questions or privacy inquiries can be opened on the project repository at [https://github.com/Oloxx/drop/issues](https://github.com/Oloxx/drop/issues). For security vulnerabilities, see [`SECURITY.md`](../SECURITY.md).
