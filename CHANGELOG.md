# Changelog

Todos los cambios publicados de **drop**, de más reciente a más antiguo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el versionado es
[SemVer](https://semver.org/lang/es/). Mientras la versión mayor sea `0`, una versión menor
puede romper compatibilidad; cuando pasa, se dice aquí.

Las notas de cada release, con los binarios, están en
[Releases](https://github.com/Oloxx/drop/releases).

## [Sin publicar]

## [0.16.0] — 2026-12-23

Compatible con la v0.15.x (protocolo 5 sin cambios).

### Añadido
- **CLI bilingüe con inglés por defecto y español configurable (EN/ES):** nuevo módulo [`cli/src/i18n.rs`](cli/src/i18n.rs) con inglés (`en`) como idioma por defecto en todos los comandos, errores, ayuda, barra de progreso y autocompletados de shell; seleccionable en español (`es`) mediante `drop config set lang es`, la variable de entorno `DROP_LANG=es` o el flag global `--lang <en|es>` (con precedencia `--lang > DROP_LANG > config.json > en`).

### Cambiado
- **Instaladores y servidor Node.js en inglés por defecto:** traducidos a inglés los scripts de instalación ([`public/install.sh`](public/install.sh), [`public/install.ps1`](public/install.ps1), [`public/install.cmd`](public/install.cmd), [`scripts/install.ps1`](scripts/install.ps1)) y los logs de consola de [`server/index.js`](server/index.js).

### Corregido
- **Instalador POSIX y estabilidad en CI/macOS/WinGet:** [`public/install.sh`](public/install.sh) deja de reflejar `TAG` no validado en `stderr`; `freePort` usa `PORT=0` en wildcard para evitar `EADDRINUSE` en macOS; [`cli/src/speed.rs`](cli/src/speed.rs) vacía el cierre en modo relay; [`scripts/winget.mjs`](scripts/winget.mjs) añade `PrivacyUrl` para el esquema WinGet 1.28.0 y los workflows actualizan acciones a Node 24.

## [0.15.1] — 2026-12-20

Compatible con la v0.15.0 (protocolo 5 sin cambios). Release de endurecimiento de seguridad tras auditoría integral.

### Seguridad
- **Autorización explícita de cadenas fanout WebRTC y verificación directa de hashes:** [`server/index.js`](server/index.js) y [`cli/src/commands/serve.rs`](cli/src/commands/serve.rs) sustituyen los `guestId` secuenciales por identificadores aleatorios de 31 bits y bloquean cualquier `signal` invitado→invitado (`RELAY_FORBIDDEN`) salvo pares autorizados por el emisor (`relay-allow` / `relay-revoke`). En [`public/app.js`](public/app.js), el receptor solo acepta marcos de control del emisor (`peerId === 0`), exige autorización `upstream` antes de aceptar ofertas de un eslabón y valida cada archivo encadenado contra el SHA-256 autoritativo `verify` recibido directamente del emisor.
- **Separación estricta de `cli-sealed` y validación SHA-256 fail-closed:** [`public/app.js`](public/app.js) procesa `cli-manifest`/`cli-start`/`cli-end`/`cli-done` exclusivamente tras descifrar `cli-sealed` (procedente de `from === 0`) y tanto la web como [`cli/src/transfer.rs`](cli/src/transfer.rs) rechazan sumas SHA-256 vacías o malformadas con comparación en tiempo constante.
- **Validación de mensajes JSON y protección de tasa en servidores de señalización:** [`server/index.js`](server/index.js) rechaza cargas JSON no objeto y tipos inválidos antes de despachar mensajes; ambos servidores comprueban `JOIN_FAIL_MAX` antes de buscar la sala sin reiniciar el contador ante un `join` exitoso, y cierran sockets al quemar una sala por `bad-guest`.
- **Actualización de dependencia `ws`:** [`package.json`](package.json) actualiza `ws` a `^8.23.0` (`8.23.4`, resuelve `GHSA-37g9-w4hg-h9qr`) manteniendo `npm audit --omit=dev` con 0 vulnerabilidades.
- **Protección anti-rollback en `drop update` y ascendencia en `drop verify-web`:** [`cli/src/commands/update.rs`](cli/src/commands/update.rs) exige coincidencia exacta `drop-v<versión>-<sufijo>` vinculando la versión al `SHA256SUMS` firmado con Minisign; [`cli/src/verifyweb.rs`](cli/src/verifyweb.rs) verifica mediante la API `compare` de GitHub que el commit servido pertenece a `main` y avisa si va por detrás.
- **Endurecimiento de UPnP/SSDP, rutas/symlinks en `drop recv`, `drop speed` por relay e instaladores web:** [`cli/src/upnp.rs`](cli/src/upnp.rs) restringe SSDP y `controlURL` a la IP LAN literal del router sin redirecciones HTTP y valida `serviceType` contra inyección CRLF; [`cli/src/transfer.rs`](cli/src/transfer.rs) y [`cli/src/commands/recv.rs`](cli/src/commands/recv.rs) bloquean prefijos `C:`, NTFS ADS, nombres reservados de Windows, `-o .` y escapes por enlaces simbólicos; [`cli/src/commands/recv.rs`](cli/src/commands/recv.rs), [`cli/src/discovery.rs`](cli/src/discovery.rs) y [`cli/src/commands/speed.rs`](cli/src/commands/speed.rs) exigen `from == 0`, acotan/filtran `offer.ips` y autentican `drop speed` por relay con `nonce` + prueba HMAC; [`public/install.sh`](public/install.sh), [`public/install.ps1`](public/install.ps1) y [`public/install.cmd`](public/install.cmd) validan semver estricto, fijan la clave pública Minisign, eliminan el fallback degradable a `/version` y refuerzan extracción y temporales.

## [0.15.0] — 2026-11-20

Compatible con la v0.14.x (protocolo 5 sin cambios).

### Añadido
- **Menú interactivo de configuración inicial y preferencias persistentes (`drop config`, #83):** [`cli/src/config.rs`](cli/src/config.rs) y [`cli/src/commands/config.rs`](cli/src/commands/config.rs) añaden persistencia en `config.json` (sin nuevas dependencias), menú interactivo `drop config`, asistente guiado `drop config init`, subcomandos `show`/`get`/`set`/`unset`/`reset`/`path`, precedencia `CLI > env > config > default` y flags de anulación puntual (`--no-config`, `--no-once`, `--no-yes`, `--qr`, `--no-overwrite`, `--resume`, `--no-relay`, `--no-expire`, `--no-direct-only`, `--limit 0`), además de ofrecer el asistente tras `drop install` y actualizar los autocompletados de shell.

### Seguridad
- **Verificación obligatoria de `cli-proof` y `peer_gate` antes de aceptar señales en relay (#66):** [`cli/src/commands/send.rs`](cli/src/commands/send.rs) y [`public/app.js`](public/app.js) bloquean `cli-accept`, `cli-retry`, `cli-ack`, `cli-complete` y `cli-error` mientras el invitado no haya completado `cli-proof` (y la aprobación de `peer_gate` en el CLI).
- **Contenido `--text` y `--clipboard` mantenido exclusivamente en RAM (#67):** [`cli/src/transfer.rs`](cli/src/transfer.rs) y [`cli/src/commands/send.rs`](cli/src/commands/send.rs) sirven textos y portapapeles directamente desde memoria (`SendItem::inline_data`) sin escribir archivos temporales en disco.

### Corregido
- **Soporte de archivos `> 2 GiB` / `> 4 GiB` en Web (#65):** [`public/shared/protocol.js`](public/shared/protocol.js) y [`public/app.js`](public/app.js) eliminan el truncamiento de 32 bits (`| 0`) en `ack`/`cli-ack`/`resume` y calculan el prefijo SHA-256 por bloques de 2 MiB para evitar OOM al reanudar archivos grandes.
- **Backpressure y fiabilidad de mensajes de control en relay (#68):** [`cli/src/commands/serve.rs`](cli/src/commands/serve.rs) sustituye la cola acotada única por una cola FIFO que limita solo tramas binarias sin descartar mensajes de control (`cli-complete`, `guest-gone`), y [`server/index.js`](server/index.js) pausa el emisor según `bufferedAmount` y corta receptores atascados al superar el tope máximo.
- **Robustez TCP, `stdin` y `--stdout` con múltiples archivos (#69):** [`cli/src/transfer.rs`](cli/src/transfer.rs), [`cli/src/commands/send.rs`](cli/src/commands/send.rs) y [`cli/src/commands/recv.rs`](cli/src/commands/recv.rs) añaden timeouts defensivos (60 s) en el handshake/lecturas TCP inactivas, reclaman `stdin` únicamente tras recibir `ready` autenticado y rechazan `--stdout` con más de un archivo de forma uniforme en LAN, TCP directo y Relay.

## [0.14.1] — 2026-11-19

Compatible con la v0.14.0 (protocolo 5 sin cambios).

### Añadido
- **Instaladores rápidos en un comando (`install.ps1`, `install.cmd`, `install.sh`):** añadidos [`public/install.ps1`](public/install.ps1) (`irm https://drop.oloxx.dev/install.ps1 | iex`), [`public/install.cmd`](public/install.cmd) (CMD con `curl.exe` + `certutil`) y [`public/install.sh`](public/install.sh) (`curl -fsSL https://drop.oloxx.dev/install.sh | sh`), servidos desde `public/` (y embebidos en `drop serve` con `text/plain`), con verificación SHA-256 contra `SHA256SUMS` y bloque de comando copiable en la tarjeta `#cli-box` de la web.
- **Auto-actualización silenciosa en segundo plano en el CLI:** [`cli/src/commands/update.rs`](cli/src/commands/update.rs) y [`cli/src/cli.rs`](cli/src/cli.rs) comprueban nuevas releases en segundo plano (como máximo cada 24 h, caché en `update-state.json`) al ejecutar comandos habituales (`send`, `recv`, `speed`, `serve`), verificando siempre `SHA256SUMS.minisig` + `SHA256SUMS` antes de reemplazar el binario para el siguiente arranque. Si `drop` está gestionado por Homebrew, WinGet o Scoop, solo muestra un aviso discreto en `stderr` con el comando de actualización. Se desactiva automáticamente en CI, en binarios no instalados y con `DROP_NO_AUTO_UPDATE=1`.

### Cambiado
- **Estructura del repositorio:** renombrada la carpeta `cli-rs/` a `cli/` en todo el proyecto, workflows de CI/release y documentación.

## [0.14.0] — 2026-11-19

Compatible con la v0.13.x (protocolo 5 sin cambios).

### Añadido
- **Respaldo automático PCP (RFC 6887):** [`cli-rs/src/natpmp.rs`](cli-rs/src/natpmp.rs) e integración en [`cli-rs/src/upnp.rs`](cli-rs/src/upnp.rs) para mapear, renovar y limpiar puertos TCP mediante PCP (v2) en el puerto `5351` cuando UPnP IGD y NAT-PMP no responden.
- **Descarga autodetectada del CLI en la web:** [`public/index.html`](public/index.html), [`public/app.js`](public/app.js) y [`public/style.css`](public/style.css) añaden la tarjeta `#cli-box` con detección local de sistema operativo y arquitectura (`Windows x64`, `macOS ARM64`, `Linux x64`, `Linux ARM64` o lista completa en móvil), obteniendo la versión activa desde `/version` sin peticiones externas hasta la descarga.
- **Logotipo vectorial y favicon en la web:** diseñados [`docs/assets/icon.svg`](docs/assets/icon.svg), [`docs/assets/logo-dark.svg`](docs/assets/logo-dark.svg), [`docs/assets/logo-light.svg`](docs/assets/logo-light.svg) y [`public/favicon.svg`](public/favicon.svg), integrados en el encabezado y `<head>` de [`public/index.html`](public/index.html) y [`public/speed.html`](public/speed.html), además de la cabecera adaptativa claro/oscuro de [`README.md`](README.md) y [`README.es.md`](README.es.md).
- **Pegado desde el portapapeles en la web (`Ctrl+V` / `Cmd+V`):** [`public/app.js`](public/app.js) y [`public/index.html`](public/index.html) permiten pegar archivos, capturas de pantalla (`image.png`, numeradas si ya están en cola) o texto plano (`clipboard.txt`) directamente en la vista de envío sin interferir con campos de texto como `#code-in`.
- **Automatización y publicación en WinGet (#40):** [`scripts/winget.mjs`](scripts/winget.mjs) verifica `SHA256SUMS.minisig` antes de generar el manifiesto WinGet 1.12.0 (`Oloxx.drop`) y abrir la PR en `microsoft/winget-pkgs`, integrado en [`.github/workflows/release.yml`](.github/workflows/release.yml) con `winget validate` en Windows (`WINGET_TOKEN` opcional) y detección ampliada en [`cli-rs/src/pkgmgr.rs`](cli-rs/src/pkgmgr.rs) para rutas de usuario y máquina (`%ProgramFiles%\WinGet\Packages`).
- **Servidor web y de señalización propio en el CLI (`drop serve`, #39):** [`cli-rs/src/commands/serve.rs`](cli-rs/src/commands/serve.rs) y [`cli-rs/build.rs`](cli-rs/build.rs) embeben `public/` dentro del binario nativo y añaden `drop serve [-p <puerto>] [-H <dir>]` con soporte HTTP (`/config`, `/healthz`, `/version`, rutas limpias y cabeceras de seguridad CSP) y servidor WebSocket de señalización y relay cifrado para trabajar en redes aisladas o autoalojado con un solo ejecutable.
- **Descubrimiento LAN por mDNS / DNS-SD (#38):** [`cli-rs/src/mdns.rs`](cli-rs/src/mdns.rs) anuncia `_drop._tcp.local` (`PTR`, `SRV`, `TXT` con `h=<roomHash>` y `p=<puerto>`, sin filtrar el secreto de 4 palabras) y consulta en paralelo al broadcast/multicast UDP de [`cli-rs/src/discovery.rs`](cli-rs/src/discovery.rs), con degradación limpia si el puerto `5353` no se puede enlazar.
- **Respaldo automático NAT-PMP (RFC 6886, #11):** [`cli-rs/src/natpmp.rs`](cli-rs/src/natpmp.rs) e integración en [`cli-rs/src/upnp.rs`](cli-rs/src/upnp.rs) para mapear, renovar y limpiar puertos TCP mediante NAT-PMP (`gw:5351`) cuando UPnP IGD no responde o falla.
- **Detección de WinGet en el gestor de paquetes (#40):** [`cli-rs/src/pkgmgr.rs`](cli-rs/src/pkgmgr.rs) detecta binarios en rutas `WinGet\Packages` / `WinGet\Links` para bloquear `drop update` / `drop install` / `drop uninstall` y sugerir `winget upgrade Oloxx.drop`.
- **Descubrimiento LAN por multicast IPv6 (#37):** [`cli-rs/src/discovery.rs`](cli-rs/src/discovery.rs) anuncia y escucha pings `drop-lan` en `ff02::1:42424` en paralelo al broadcast IPv4, con soporte de conexión TCP para direcciones link-local con zona (`fe80::...%scope_id`) en [`connect_host`](cli-rs/src/discovery.rs).

### Seguridad
- **Validación de `X-Forwarded-For` y proxies de confianza (#59):** [`server/index.js`](server/index.js) ignora `X-Forwarded-For` por defecto y solo extrae la IP real del cliente (de derecha a izquierda) cuando el socket entra desde `DROP_TRUST_PROXY` (`loopback,private` en [docker-compose.yml](docker-compose.yml)), mientras que [Caddyfile](Caddyfile) sobrescribe la cabecera con `{remote_host}`.
- **Restricción de peers en `coturn` (#60):** añadidas reglas `--denied-peer-ip` en [docker-compose.yml](docker-compose.yml) para bloquear retransmisiones hacia loopback, redes privadas RFC 1918/CGNAT, link-local y metadatos cloud (`169.254.0.0/16`).
- **Comparación en tiempo constante en el cliente web (#62):** [`public/app.js`](public/app.js) verifica las pruebas de sala (`proofFromKey` y `secretProof`) con [`timingSafeEqualStr`](public/shared/e2ee.js) en lugar de `!==`, y [`cli-rs/tests/transfer_test.rs`](cli-rs/tests/transfer_test.rs) añade test de regresión contra tramas TCP sobredimensionadas (#61).

### Cambiado
- **Requisito mínimo de Node.js (#63):** `engines.node` actualizado a `>=22.9.0` en [`package.json`](package.json) y documentación en consonancia con `--env-file-if-exists` y los runners de CI.

### Corregido
- **Fiabilidad de UPnP/STUN y conexión directa CLI ↔ CLI en Windows y WAN:** [`cli-rs/src/upnp.rs`](cli-rs/src/upnp.rs) ignora errores `WSAECONNRESET` (`ConnectionReset`) por ICMP en SSDP, añade reintentos `M-SEARCH` y perfiles `IGD:2` / `WANPPPConnection:1`; [`cli-rs/src/stun.rs`](cli-rs/src/stun.rs) reintenta peticiones UDP; [`cli-rs/src/commands/send.rs`](cli-rs/src/commands/send.rs) evita *lost-wakeup* y espera UPnP/STUN en paralelo (3,5 s) antes de emitir `cli-offer`; [`cli-rs/src/commands/recv.rs`](cli-rs/src/commands/recv.rs) amplía el sondeo TCP directo en WAN a 3,5 s.
- **Binario Windows autocontenido (sin `VCRUNTIME140.dll`):** [`.cargo/config.toml`](.cargo/config.toml) enlaza estáticamente el CRT en `x86_64-pc-windows-msvc` (`+crt-static`) para evitar el error `0xC0000135` en equipos Windows limpios sin *Visual C++ Redistributable*.

### Eliminado
- **Compilación y releases para `macos-x64` (macOS Intel):** retirado de [`.github/workflows/release.yml`](.github/workflows/release.yml), [`package.json`](package.json) y enlaces de descarga para centrarse en macOS Apple Silicon (`macos-arm64`), Windows x64 y Linux x64/ARM64.
- **Publicación del CLI en npm (#40):** descartada tras migrar el CLI a binario nativo estático en Rust (`cli-rs/`) sin dependencia de Node.js; `package.json` conserva `"private": true` y la distribución se cubre con Homebrew, Scoop, WinGet y binarios firmados.

## [0.13.0] — 2026-11-15

Compatible con la v0.12.x (protocolo 5 sin cambios).

### Cambiado
- **CLI reescrito en Rust (`cli-rs/`):** sustitución completa del ejecutable Node.js SEA (`cli/`) por un binario nativo estático compilado con Cargo manteniendo paridad completa de comandos, flags, protocolo 5, cifrado E2EE, STUN, UPnP, Minisign y compatibilidad web ↔ CLI.
- **Peso, arranque y rendimiento:** reducción del binario Windows x64 de ~`80.54 MiB` (base `node.exe` SEA) a `5.38 MiB`, arranque en frío ~`7.2×` más rápido (`15.01 ms` vs `108.79 ms`), ~`5×` menos memoria activa y >`4×` más caudal cifrado TCP en memoria (`2697 MB/s` vs `662 MB/s` en loopback). Ver comparativa en [`docs/RUST-MIGRATION.md`](docs/RUST-MIGRATION.md).
- **CI y releases multiplataforma:** compilación nativa en [`.github/workflows/release.yml`](.github/workflows/release.yml) para Windows x64, Linux x64/ARM64 (`musl`) y macOS ARM64/Intel (`codesign` ad-hoc), conservando verificación SHA-256 + Minisign.

### Eliminado
- **Artefactos heredados del CLI Node.js SEA:** retirados `cli/`, `sea-config.json`, `scripts/build-cross.mjs`, `scripts/shasums.mjs` y sus pruebas asociadas.

## [0.12.0] — 2026-11-14

Compatible con la v0.11.x (protocolo 5 sin cambios).

### Añadido
- **Lotes como `.zip` en streaming en el receptor web:** cuando llegan varios archivos (o una carpeta enviada desde el CLI), la opción **download as .zip** (marcada por defecto a partir de 4 archivos o con rutas de carpeta) permite empaquetarlos al vuelo con [`public/shared/zip.js`](public/shared/zip.js) (Store, UTF-8, CRC-32, ZIP64 automático si pasa de 4 GiB) y bajarlos por *Service Worker* [`public/sw.js`](public/sw.js) (o Blob si es pequeño) con memoria constante y la misma verificación SHA-256 por archivo.

### Cambiado
- **Rediseño visual monocromo de la web:** nueva paleta oscura de alto contraste (`--accent`, `--accent-hover`, verde/rojo puntuales) en [`public/style.css`](public/style.css), [`public/index.html`](public/index.html), [`public/speed.html`](public/speed.html) y el código QR ([`public/shared/qr.js`](public/shared/qr.js)), junto con cabecera de navegación actualizada y umbrales WCAG AA verificados en `test/a11y.test.mjs`.
- **Dependencias:** actualización de dependencias transitivas de `express` (`npm audit`).

### Eliminado
- **Envío de carpetas y *File System Access* (`showDirectoryPicker`) en la web:** el cliente web pasa a centrarse en archivos (individuales o por lotes), retirando el selector/arrastre de carpetas en la página y la escritura directa a carpeta mediante `showDirectoryPicker` (junto con su reanudación por archivo en navegador). El soporte completo de carpetas y `-o <carpeta>` sigue disponible en el CLI.

## [0.11.0] — 2026-11-13

Compatible con la v0.10.x (protocolo 5 sin cambios).

### Añadido
- **STUN en el CLI para conexiones WAN (#11):** [`cli/src/stun.js`](cli/src/stun.js) consulta servidores STUN (RFC 5389) por UDP en paralelo a UPnP para incluir la IP pública IPv4 en `cli-offer` y `cli-speed-offer` incluso cuando UPnP no responde o la señalización entra por IPv6. Respeta `DROP_NO_STUN` y `DROP_STUN_SERVER`, y comparte `resolveOfferCandidates` entre `drop send` y `drop speed`.
- **Modelo de amenazas completo:** [`docs/THREAT-MODEL.md`](docs/THREAT-MODEL.md), enlazado desde [`SECURITY.md`](SECURITY.md).
- **Documentación en inglés:** [`README.en.md`](README.en.md), con los enlaces de descarga validados en `test/version.test.mjs`.
- **Vectores criptográficos oficiales:** pruebas contra vectores FIPS 180-4 (SHA-256), RFC 4231 (HMAC-SHA256), RFC 6070 (PBKDF2-HMAC-SHA256) y RFC 7914 (scrypt) en `test/e2ee.test.mjs`.

### Cambiado
- **Parser del CLI más estricto:** `install`, `uninstall` y `update` solo coinciden como primera palabra (evitando que `drop send install` dispare `installSelf`), `--help` funciona tras cualquier suborden, se rechazan opciones desconocidas, valores faltantes y puertos/tiempos fuera de rango, y se añade soporte para `--`.
- **Endurecimiento criptográfico:** verificación de `cli-proof` en tiempo constante (`verifyProof` con `crypto.timingSafeEqual` en `cli/src/crypto.js`), comprobación de límites en `scrypt.js` (`N <= 0x80000000`, `dkLen >= 1`) y validación de `frame.box` en `e2ee.js`.
- **Workflow de release:** `release.yml` exige `DROP_REQUIRE_CHROME=1` en `verificar` y ejecuta el binario `linux-arm64` en `ubuntu-24.04-arm` antes de publicar.
- **Documentación operativa:** tabla honesta de velocidades por ruta (LAN, WAN directo, relay y WebRTC) en `README.md`, y procedimiento de copia de seguridad y rotación de `TURN_SECRET` y `DROP_SIGNING_KEY` en `DEPLOY-VPS.md`.

## [0.10.1] — 2026-09-27

### Cambiado
- **Aceptar la descarga con Enter en el CLI**: el mensaje de confirmación `¿Le dejas descargar?` pasa a mostrar `(S/n): ` y se puede aceptar pulsando directamente Enter sin necesidad de escribir `s`.

## [0.10.0] — 2026-09-23

> **Rompe compatibilidad con la v0.9.x:** el protocolo pasa a la versión 5 (selección de
> archivos). Un `drop` viejo y uno nuevo se rechazan con un mensaje que pide `drop update`.

### Añadido
- **Bajar solo parte del envío** (#10). En la web cada archivo de la oferta tiene su casilla,
  todas marcadas, con `select none`/`select all`; **receive** baja lo marcado y lo demás queda
  tachado. En el CLI, `drop recv <código> --only "*.jpg,fotos/**"`: un patrón sin `/` casa con
  el nombre en cualquier carpeta, con `/` con el final de la ruta, con `/` delante desde la raíz;
  `*` no cruza carpetas y `**` sí. Si no casa nada no se descarga y se enseña qué trae el envío.
  La elección viaja como índices del manifiesto (`files` en `accept`, `ready` y `cli-accept`), el
  emisor solo manda eso, y el progreso, los acuses y "entregado" cuentan lo pedido. Un `.part` de
  un archivo no pedido no se toca. En la cadena de reenvío solo se encadena a quien ha elegido
  lo mismo.
- **Rompe compatibilidad:** `PROTOCOL_VERSION` sube a 5. Un emisor v4 ignoraría `files` y
  mandaría el lote entero a quien ha pedido tres archivos.
- **Reanudar en las combinaciones con navegador** (#58).
  - **Web → CLI:** la pestaña ya no ignora los `.part` del `drop recv`. Comprueba cada prefijo contra
    su archivo (SHA-256, como el CLI) y sigue desde ahí; si no es suyo, lo manda entero y el receptor
    lo guarda con otro nombre sin tocar el `.part`. Mientras hashea un prefijo grande (en JS, ~80 MB/s)
    le manda `cli-wait` al receptor cada 5 s para que no salte su reloj de 60 s.
  - **Receptor web con carpeta elegida, desde la web o desde el CLI:** se retoma por archivo. Lo que ya
    está entero en la carpeta se hashea, se ofrece en el `resume` del `accept`/`cli-accept`, y si el
    emisor confirma que es el suyo no vuelve a bajar. A mitad de un archivo no se puede: File System
    Access solo escribe al nombre bueno al cerrar, así que un corte no deja nada. El README lo explica.
- **Accesibilidad básica en la web.**
  - El gris de texto secundario (`--muted`) pasa de `#565f89` (2,8:1 sobre el fondo) a `#828bb8`
    (4,7:1 o más), de la misma familia Tokyo Night. `test/a11y.test.mjs` calcula el contraste de
    todos los colores de texto sobre los tres fondos y falla por debajo de 4,5:1.
  - La zona de soltar se alcanza con Tab: el selector de archivos estaba `hidden` y ahora está
    oculto solo a la vista, con el foco pintado en la zona entera.
  - Un lector de pantalla oye lo importante aunque el foco esté en otra parte: la llegada de una
    oferta y el final o el fallo de cada transferencia (`aria-live`), sin los porcentajes. Las
    barras son `progressbar` con su valor, los errores `role="alert"` y cada × dice qué quita.
  - `prefers-reduced-motion` también para la animación de la barra de tamaño desconocido.
- **`drop verify-web [url]`: comprobar que una web de drop sirve el código del repositorio.** El
  servidor dice qué commit sirve en `/version` (lo pasa el despliegue como `DROP_COMMIT`), la API de
  GitHub da el hash de cada archivo de `public/` en ese commit y se compara con lo que se descarga
  del servidor. Sale con error si algo no cuadra o si el commit no está en el repositorio público.
  Solo prueba lo que el servidor te ha servido a ti, y lo dice.
- **Homebrew y Scoop** (#40, primera mitad): `brew install oloxx/tap/drop` y `scoop install
  oloxx/drop`, desde `Oloxx/homebrew-tap` y `Oloxx/scoop-bucket`. Sus manifiestos se regeneran
  solos con cada release, solo después de verificar la firma minisign del `SHA256SUMS`, y se
  prueban instalando de verdad en macOS, Linux y Windows. Instalado así no hay avisos de
  Gatekeeper ni SmartScreen.
- **`drop` sabe si lo ha instalado Homebrew o Scoop** (`cli/src/pkgmgr.js`). Entonces no se
  autoinstala al ejecutarlo sin argumentos, y `drop update`, `drop install` y `drop uninstall`
  dicen qué orden del gestor usar en vez de dejar dos copias.
- **Política de compatibilidad** en `docs/COMPATIBILITY.md`: el protocolo 5 es el de toda la
  1.x, qué más se congela (señalización, formato del código, órdenes y flags del CLI, variables
  del servidor) y cómo se añaden cosas sin romper: lo desconocido se ignora, lo nuevo es
  opcional y lo que obliga al otro extremo se anuncia en `features`, un campo reservado desde ya.
  `test/compat.test.mjs` comprueba que los receptores y emisores de hoy ignoran campos, marcos y
  capacidades que no conocen, y falla si el número cambia antes de la 2.0.
- **El cliente web tiene un test de extremo a extremo en la suite** (`test/web.test.mjs`):
  dos pestañas de Chrome, un archivo de 6 MB, la misma huella en las dos y SHA-256 al final.
  Se salta sin Chrome; el CI lo exige en Linux con `DROP_REQUIRE_CHROME=1`.
- **`drop completion bash|zsh|fish|powershell`** imprime el autocompletado del shell: órdenes,
  los flags que valen para cada una, carpetas tras `-o` y archivos tras `send`. No toca ningún
  perfil por su cuenta. Un test saca todos los flags del parser y falla si alguno falta en
  `--help` o en la tabla del autocompletado.
- `docs/PROTOCOL.md`: el protocolo web entero (señalización, DataChannel, cadena de reenvío,
  reparación) en un documento, con lo que se congela en la 1.0 y lo que se puede extender.

### Documentación
- **Avisos de macOS y Windows al descargar con el navegador** (#24, #57). Los binarios llevan la
  firma minisign del proyecto pero no un certificado de Apple o Microsoft, que cuestan dinero cada
  año; el README explica cómo pasar Gatekeeper (`xattr -d com.apple.quarantine`, *Abrir
  igualmente*) y SmartScreen (*Ejecutar de todas formas*, `Unblock-File`), y recomienda descargar
  con `curl`, que no marca el archivo y no provoca ningún aviso.

### Eliminado
- `fly.toml`. Nunca se probó y ningún workflow lo usaba; el despliegue es el de `DEPLOY-VPS.md`,
  que ahora dice por qué es una sola instancia a propósito.

### Corregido
- **El receptor web podía comprobar un archivo con el hash del siguiente.** El `end` calculaba el
  SHA-256 dentro de la cola de escrituras, y si el `start` del archivo siguiente llegaba antes de que
  se vaciara, ya había cambiado el hasher. Con escrituras a disco lentas daba un falso error de
  integridad. Ahora se coge el hasher al recibir el `end`.
- **`retry` en la web contra un `drop send` por relay reenviaba con los índices corridos.** El
  emisor mandaba `files.slice(i)` y el `cli-start` del archivo `i` salía como índice 0, así que
  la pestaña marcaba como verificado el archivo equivocado. Ahora reenvía por índice del
  manifiesto, y solo lo que el receptor había pedido.
- **El receptor web ya no se queda en `handshake…` para siempre.** Si el emisor cierra la
  pestaña antes de que se acepte, si ICE falla sin ruta ni TURN, o si el servidor cae antes de
  que abra el DataChannel, se retira la oferta y se explica qué ha pasado, con el cuadro para
  teclear otro código. Con el canal ya abierto la transferencia sigue aunque el servidor
  desaparezca, y el emisor avisa de que el código ha dejado de valer para receptores nuevos.

## [0.9.0] — 2026-09-20

> **Rompe compatibilidad con la v0.8.x:** el protocolo pasa a la versión 4 (tamaño desconocido).
> Un `drop` viejo y uno nuevo se rechazan con un mensaje que pide `drop update`, y la web
> rechaza a un CLI de la v0.8 al recibir.

### Añadido
- **Enviar por tubería** con `drop send -` (#29). Lee de la entrada estándar y lo manda según
  llega, sin archivo temporal y sin saber cuánto va a ocupar: `tar czf - proyecto/ | drop send -
  --name proyecto.tgz` en un lado y `drop recv <código> -o - | tar xzf -` en el otro. `--name`
  pone el nombre con el que llega (por defecto `stdin`). Como una tubería no se rebobina, el
  envío sirve a un solo receptor y cierra el canal al terminar; si el receptor se cae a medias el
  emisor sale con error en vez de esperar a otro. El SHA-256 se calcula sobre la marcha y se
  verifica al final como siempre. Sin total, la barra del CLI enseña solo bytes y velocidad, y
  la web pinta el archivo como `stream` con una barra rayada.
- **Descarga en streaming sin File System Access** (#55). Donde no hay `showDirectoryPicker`
  (Firefox, Safari de escritorio y todo iOS) el receptor web acumulaba el archivo entero en
  memoria y una pestaña moría sin mensaje con un vídeo grande. Ahora un Service Worker
  (`public/sw.js`, sin dependencias) sirve la descarga como respuesta HTTP en streaming: la
  página lo alimenta trozo a trozo con contrapresión por créditos y el navegador escribe a
  Descargas según llega, con memoria constante. Se usa a partir de 32 MB o sin tamaño
  conocido; si el SHA-256 no cuadra la respuesta se rompe y el navegador marca la descarga
  como fallida. Sin worker (contexto no seguro, navegador antiguo) se sigue por Blob. El worker
  no cachea nada y solo contesta a `/__drop-download/…`; la CSP no cambia.
- **IPv6 en las rutas directas** (#37, primera mitad). Las direcciones IPv6 globales y únicas
  locales (`fc00::/7`, la de una VPN tipo Tailscale) van en las candidatas de la oferta junto a
  las IPv4, el emisor escucha en las dos familias (`::`, con vuelta a `0.0.0.0` si el sistema no
  tiene IPv6) y el receptor las ordena con las demás y las sondea escalonadas. En una red solo
  IPv6 ya hay ruta directa en vez de caer siempre al relay. El formato de `ips` no cambia:
  cadenas sueltas sin campo de familia, y así se queda para la 1.0. Falta el descubrimiento
  local por multicast IPv6 (sigue en #37).
- **Rompe compatibilidad:** `PROTOCOL_VERSION` sube a 4. Un archivo del manifiesto (por TCP y
  en `cli-manifest`/`cli-start` por relay) puede llevar `size: null`; un receptor v3 se creería
  el total y acabaría con `NaN` en la barra y sin mandar el último acuse, así que se rechaza.

## [0.8.0] — 2026-09-20

> **Rompe compatibilidad con la v0.3.5:** el token largo (`T_9q_4uzB9iJAf8x`) deja de existir
> en las tres partes. `PROTOCOL_VERSION` no cambia: una v0.7.x y una v0.8.0 se siguen hablando.

### Eliminado
- **El camino de la v0.3.5.** El servidor ya no sirve tokens de 96 bits a quien no pide
  `v:2`: contesta `VERSION` y cierra. `parseCode` y `splitForKey` no reconocen el token viejo
  (`legacy` desaparece de lo que devuelven), `deriveKey` pierde la rama HKDF y el CLI el aviso
  de "código en formato antiguo". Estaba marcado `@deprecated` desde la v0.4.0 para irse en la
  v0.5.0. `/speed` sigue teniendo un identificador largo, pero lo pide con `link: true`.

### Añadido
- **Cuota de caudal para el relay WebSocket** (#56). `DROP_RELAY_LIMIT` (por sala) y
  `DROP_RELAY_LIMIT_TOTAL` (todo el proceso), en `10M`, `500K`, `1.5G` como `--limit`. Al
  pasarse el servidor pausa el socket el tiempo justo y el emisor se frena por contrapresión:
  ninguna transferencia se corta, llega entera y más despacio. Sin definir no cambia nada.
  Están en `.env.example`, en `docker-compose.yml` y en `DEPLOY-VPS.md`.
- **Métricas en `/healthz`:** salas e invitados activos, salas abiertas desde el arranque,
  bytes y frames relayed, veces que ha saltado la cuota y rechazos por motivo (`NOT_FOUND`,
  `RATE_LIMITED`, `ROOM_FULL`, `VERSION`…). Viven en el proceso y vuelven a cero al reiniciar.
- **Vista para navegadores sin WebRTC.** Sin `RTCPeerConnection` (Tor Browser, Firefox con
  `media.peerconnection.enabled=false`) la web explica el motivo y enseña el código que venía
  en el enlace para abrirlo en otro navegador o con el CLI, en vez de fallar al abrir el canal.
- `SECURITY.md`: cómo reportar, qué versiones tienen soporte y el modelo de amenazas en corto.
- Checklist de release en `CONTRIBUTING.md`.
- `npm audit --omit=dev --audit-level=moderate` en el CI, y un guardia para que `dependencies`
  siga teniendo dos entradas.

### Cambiado
- La tabla de interoperabilidad del README dice qué combinación reanuda un corte, y la de
  "Dos modos de uso" ya no afirma que la compatibilidad es solo CLI → Web.
- `express` arrastraba un `qs` con dos avisos moderados; `package-lock.json` actualizado.

## [0.7.1] — 2026-09-14

### Corregido
- `drop --help` fallaba en los binarios de la 0.7.0 por un acento grave suelto en el texto de
  ayuda; el workflow de release lo detectó y la 0.7.0 no llegó a publicarse. Esta es la misma
  versión con ese arreglo y un test que arranca la ayuda.

## [0.7.0] — 2026-09-14

> **Rompe compatibilidad con la v0.6.x:** el protocolo pasa a la versión 3 (reanudación).
> Un `drop` viejo y uno nuevo se rechazan con un mensaje que pide `drop update`.

### Añadido
- **Reanudar transferencias cortadas** en el CLI (#21). Si se cae la conexión (o se mata el
  receptor) el `.part` se queda con lo que llegó, y el siguiente `drop recv` con el mismo código
  sigue desde ahí, por TCP directo y por relay. El emisor comprueba antes que el prefijo es de
  su archivo (SHA-256 de los primeros bytes) para no coser dos descargas distintas: si no
  cuadra, se manda entero a `nombre (2).ext` y el `.part` ajeno no se toca. `--no-resume`
  fuerza empezar de cero. La barra de progreso arranca donde se quedó y la velocidad media no
  cuenta lo que ya estaba en disco.
- **Rompe compatibilidad:** `PROTOCOL_VERSION` sube a 3. Por TCP directo el receptor contesta
  al manifiesto con `ready` (los `.part` que tiene) y el emisor abre cada archivo con `start` y
  su offset; por relay va lo mismo en `cli-accept` y `cli-start`. Un emisor web ignora la
  petición y manda desde cero, como hasta ahora.

## [0.6.0] — 2026-09-13

> **Rompe compatibilidad con la v0.5.x:** el protocolo pasa a la versión 2 (relay cifrado).
> Un `drop` viejo y uno nuevo se rechazan con un mensaje que pide `drop update`.

### Seguridad
- **El relay va cifrado de extremo a extremo.** Cuando no hay TCP directo (o el receptor es un
  navegador) los archivos pasaban por el servidor en claro; ahora cada trozo y cada marco de
  control viajan en AES-256-GCM con la clave scrypt del código. El navegador deriva esa clave con
  una implementación propia de scrypt (`public/shared/scrypt.js`) y la prueba de conocimiento del
  código pasa a ser un HMAC con la clave, no un hash de las palabras (#3).
- **Rompe compatibilidad:** `PROTOCOL_VERSION` sube a 2. Un `drop` anterior y uno nuevo se
  rechazan mutuamente con un mensaje que pide actualizar, en vez de entenderse a medias.

### Añadido
- **Carpetas enteras**, en el CLI (`drop send fotos/`) y en la web (arrastrar una carpeta o
  *pick a folder*): cada archivo viaja con su ruta relativa (`path` en el manifiesto) y el
  receptor recrea el árbol; el CLI acepta esas rutas solo hacia abajo (`safeOutputPath`) y
  la web las crea con `getDirectoryHandle` tramo a tramo (#5).
- **Web → CLI:** `drop recv` ya recibe de un canal abierto desde el navegador. El CLI se
  presenta como tal al entrar en la sala (`name: 'cli'` en el join) y la página le sirve por el
  relay del servidor con el mismo protocolo y cifrado que usa `drop send` hacia un navegador:
  la matriz de interoperabilidad queda completa (#27).
- Código QR del enlace, generado sin dependencias en `public/shared/qr.js` (ISO 18004, modo
  bytes, versiones 1-40, mascara por penalización): botón **qr** junto al enlace en la web (#4)
  y pintado con caracteres de bloque bajo el código en `drop send`, solo en una terminal y
  con `--no-qr` para quitarlo (#35).
- La web avisa al terminar una transferencia: una campanita sintetizada con la Web Audio API
  (sin ficheros de audio, sigue sin haber peticiones a terceros) y una notificación del
  sistema si la pestaña no está a la vista. Interruptor `alerts on/off` en la cabecera (#9).
- `--limit 10M` (`500K`, `1.5G`) limita el ancho de banda en el emisor y en el receptor, con un
  cubo de fichas que admite déficit para que un trozo mayor que la tasa no se atasque (#36).
- Progreso por archivo además del total, en el CLI (una línea `[2/5] foto.jpg 45% · 1,2 MB /
  5 MB` encima de la barra, solo con varios archivos) y en la web (en la fila de progreso). Sale
  del acumulado y del manifiesto, así que vale igual para emisor y receptor (#33).
- `drop send --text "..."` y `--clipboard` envían un fragmento sin crear un archivo antes, y
  `drop recv --stdout` (o `-o -`) vuelca lo recibido por la tubería con los mensajes en stderr
  (#34).
- `drop send --once` cierra el canal tras la primera descarga completa y `--expire 10m` lo
  hace caducar solo (`90s`, `10m`, `2h`). Ninguno corta una descarga en curso: se deja de
  aceptar gente y se sale al terminar (#28).
- `npm run bench:webrelay`: transferencia real `drop send --relay` → Chrome, comprobando el
  SHA-256 y que la huella coincide en los dos lados.
- Tests en Linux, macOS y Windows antes de desplegar a producción, y la suite arranca su propio
  servidor de señalización: `npm test` ya no necesita nada levantado a mano (#22, #23).
- `LICENSE` (Apache 2.0), `CONTRIBUTING.md` y este `CHANGELOG.md` (#31).
- El despliegue recrea Caddy cuando cambia su configuracion: el bind-mount de un fichero suelto
  ata el montaje al inode y el contenedor seguia sirviendo el Caddyfile viejo.
- Cabeceras de seguridad en todas las respuestas: CSP ajustada a lo que la web usa de verdad,
  `X-Content-Type-Options`, `Referrer-Policy` y `Permissions-Policy`; HSTS en Caddy (#30).

### Cambiado
- Un solo idioma por superficie: la web entera en inglés (se han ido los `verificado`,
  `reintentar` y `Discrepancia de integridad` sueltos) y el CLI en español; los errores de
  código inválido de `public/shared/codes.js` salen en el idioma de quien los pide
  (`parseCode(input, { lang })`) (#41).
- La versión del CLI sale solo del `package.json` y esbuild la mete en el binario al compilar:
  se acabó la constante escrita a mano que descuadraba `drop update` (#26).
- El contenedor corre como el usuario `node`, sin privilegios, y declara un `HEALTHCHECK` (#30).
- Una sola implementación de SHA-256, en `public/shared/sha256.js`, que comparten la web y sus
  tests: antes el test validaba una copia del código (#25).

## [0.5.2] — 2026-09-11

### Añadido
- **Releases firmadas con Ed25519** en formato minisign. Cada release lleva `SHA256SUMS` y
  `SHA256SUMS.minisig`: el hash dice que el binario llegó entero, la firma dice quién lo
  publicó (#16).
- `drop update` **rechaza una release sin firma**; `--allow-unsigned` es el escape para las
  anteriores a esta versión.

## [0.5.1] — 2026-09-10

### Añadido
- **TURN efímero**: `/config` firma credenciales que caducan (12 h por defecto) en vez de
  repartir un usuario y una contraseña perpetuos, con lo que el relay dejaba de ser propio
  (#2).
- **Cuotas en el servidor de señalización**: salas por IP y minuto, receptores por sala, salas
  totales, caducidad por inactividad y un cubo de mensajes por socket. `maxPayload` baja de los
  100 MiB que trae `ws` por defecto a 256 KiB (#7).
- **Huella corta de sesión (SAS)** para detectar a un intermediario comparando cuatro palabras
  por otro canal, y confirmación explícita del emisor antes de servir a un receptor (#14, #15).

### Corregido
- El CLI cierra el descriptor del archivo en `finally`, y deja de avisar de `DEP0137`.

## [0.5.0] — 2026-09-06

### Corregido
- **Path traversal y sobrescrituras en el receptor**: los nombres que llegan en el manifiesto se
  sanean antes de tocar el disco, cada archivo se escribe en `.part` y solo se renombra cuando
  el SHA-256 cuadra (#17, #18, #19).
- Errores legibles en lugar de volcados de pila: `EADDRINUSE`, código equivocado, versión de
  protocolo distinta.

## [0.4.2] — 2026-09-05

### Corregido
- El mapeo UPnP se renueva periódicamente, se limpia al salir y reintenta si el puerto está
  cogido.

## [0.4.1] — 2026-09-05

### Corregido
- Path traversal en el receptor del CLI.
- El relay se colgaba al pasar de 8 MB: el receptor no acusaba recibo y el emisor se quedaba
  esperando con la ventana llena.

## [0.4.0] — 2026-09-05

### Añadido
- **Códigos de sala memorizables** del tipo `4271-lemon-radar-tiger-orbit`, que se pueden dictar
  por teléfono.
- **Releases automáticas** al empujar un tag: los cinco binarios se compilan y **se ejecutan** en
  su plataforma nativa antes de publicarse, con checksums y firma ad-hoc en macOS.

### Corregido
- El blob SEA se genera con el Node exacto de los binarios base: mezclarlos producía ejecutables
  que morían al arrancar en todas las plataformas a la vez.

## [0.3.5] — 2026-09-04

### Añadido
- **Mapeo automático de puertos por UPnP** y detección de la IP pública, para conexiones
  directas por internet sin tocar el router.
- Sondeo concurrente al estilo *Happy Eyeballs*: se prueban en paralelo LAN, VPN y WAN y se
  adopta la primera que responde.
- `-p, --port` para fijar el puerto de escucha.

## [0.3.4] — 2026-09-04

### Corregido
- Condiciones de carrera en enlaces de 1 Gbps: cola de mensajes de control persistente para que
  el cambio de fase no se pierda bajo carga.

## [0.3.3] — 2026-09-04

### Cambiado
- El medidor de velocidad deja de cifrar el relleno, que era el cuello de botella en Raspberry
  Pi y equipos ARM: ahora mide la red y no la CPU.

## [0.3.2] — 2026-09-04

### Añadido
- Broadcast UDP por todas las interfaces, para equipos con varias tarjetas de red.

## [0.3.1] — 2026-09-04

### Corregido
- Solapamiento de texto en la consola al reportar la latencia.

## [0.3.0] — 2026-09-04

### Añadido
- **Verificación de integridad SHA-256** de cada archivo en las dos puntas.
- **`drop speed`**: medidor de velocidad entre dos terminales, con RTT, medición en los dos
  sentidos y elección automática entre TCP directo y relay.

## [0.2.4] — 2026-09-03

### Añadido
- Resumen y métricas al terminar una transferencia.

## [0.2.3] — 2026-09-03

### Añadido
- **`drop update`**: comprueba la última release en GitHub y sustituye el binario instalado.
- Los binarios llevan la versión en el nombre.

## [0.2.2] — 2026-09-03

### Cambiado
- El canal del emisor se queda abierto hasta `Ctrl+C`, para que varias personas descarguen a la
  vez o una detrás de otra.
- Ejecutar `drop recv` desde `System32` redirige la descarga a la carpeta de descargas del
  usuario, en vez de fallar con `EPERM`.

## [0.2.1] — 2026-09-03

### Corregido
- El receptor esperaba un mensaje con otro nombre que el que mandaba el emisor.
- Caída automática a relay por WebSocket cuando la ruta directa no es posible.

## [0.2.0] — 2026-09-03

Primera release con binarios autónomos.

### Añadido
- **CLI** de transferencia P2P por TCP con AES-256-GCM, a 100-115 MB/s.
- Ejecutables para las cinco plataformas, sin Node.js instalado, que se añaden solos al PATH.
- **Interoperabilidad CLI ↔ web**: lo enviado desde la terminal se descarga desde cualquier
  navegador.
- Descubrimiento en la red local por broadcast UDP.

[Sin publicar]: https://github.com/Oloxx/drop/compare/v0.13.0...HEAD
[0.13.0]: https://github.com/Oloxx/drop/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/Oloxx/drop/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Oloxx/drop/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/Oloxx/drop/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/Oloxx/drop/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Oloxx/drop/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/Oloxx/drop/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/Oloxx/drop/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/Oloxx/drop/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Oloxx/drop/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/Oloxx/drop/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/Oloxx/drop/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/Oloxx/drop/compare/v0.4.2...v0.5.0
[0.4.2]: https://github.com/Oloxx/drop/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/Oloxx/drop/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/Oloxx/drop/compare/v0.3.5...v0.4.0
[0.3.5]: https://github.com/Oloxx/drop/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/Oloxx/drop/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/Oloxx/drop/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/Oloxx/drop/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/Oloxx/drop/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/Oloxx/drop/compare/v0.2.4...v0.3.0
[0.2.4]: https://github.com/Oloxx/drop/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/Oloxx/drop/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/Oloxx/drop/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/Oloxx/drop/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/Oloxx/drop/releases/tag/v0.2.0
