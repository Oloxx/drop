// Command-line interface and argument parsing for drop.

use std::env;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::OnceLock;

use regex::Regex;

use crate::completion::{SHELLS, completion_script};
use crate::config::{
    Config, effective_auto_update, effective_lang, effective_server, expand_tilde,
    load_active_config, peek_active_config, validate_server_url,
};
use crate::i18n::{is_es, parse_lang, set_lang, t};
use crate::pkgmgr::package_manager_of;
use crate::select::parse_patterns;
use crate::throttle::parse_rate;
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, RESET, YELLOW};

pub const VERSION: &str = env!("DROP_VERSION");
pub const PUBLIC_KEY: &str = "RWQqNnfqvCrj+eavJ9njz2vCoHaC8YnLqjsvNBMndz3hBroQLpou7+Kp";

pub fn default_server() -> String {
    env::var("DROP_SERVER")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "https://drop.oloxx.dev".to_string())
}

pub fn get_install_dir() -> PathBuf {
    if cfg!(windows) {
        let local_app_data = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let profile = env::var_os("USERPROFILE")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("C:\\"));
                profile.join("AppData").join("Local")
            });
        local_app_data.join("Programs").join("drop")
    } else {
        let home = env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"));
        home.join(".local").join("bin")
    }
}

pub fn is_installed(exec_path: &Path) -> bool {
    let install_dir = get_install_dir();
    let Some(current_dir) = exec_path.parent() else {
        return false;
    };
    let a = std::fs::canonicalize(&install_dir).unwrap_or(install_dir);
    let b = std::fs::canonicalize(current_dir).unwrap_or_else(|_| current_dir.to_path_buf());
    a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())
}

pub fn format_help() -> String {
    let default_srv = default_server();
    if is_es() {
        format!(
            r#"
{BOLD}drop{RESET} — transferencia P2P de archivos a máxima velocidad ({CYAN}v{VERSION}{RESET})

{BOLD}USO:{RESET}
  drop send <archivo1> [archivo2 ...]   Envía uno o varios archivos
  drop send <carpeta>                   Envía una carpeta entera, con su árbol
  drop send --text "..."                Envía un texto sin crear un archivo antes
  drop send --clipboard                 Envía el contenido del portapapeles
  ... | drop send -                     Envía lo que llegue por la entrada estándar
  drop recv <código-o-enlace>           Recibe los archivos
  drop recv <código> --stdout           Escribe lo recibido en la salida estándar
  drop speed [código-o-enlace]          Mide la velocidad de transferencia entre 2 clientes CLI
  drop serve [-p <puerto>] [-H <dir>]   Levanta el servidor web y de señalización local
  drop config [subcomando]              Menú interactivo y gestión de preferencias por defecto
  drop verify-web [url]                 Comprueba que una web de drop sirve el código del repositorio
  drop update                           Busca e instala la última versión disponible
  drop install                          Instala drop en el sistema y lo añade al PATH
  drop uninstall                        Desinstala drop del sistema
  drop completion <shell>               Imprime el autocompletado (bash, zsh, fish, powershell)

{BOLD}OPCIONES:{RESET}
  --lang <en|es>         Idioma del CLI para esta ejecución (por defecto: en)
  -t, --time <segundos>  Duración de cada fase del test de velocidad (por defecto: 5s)
  -p, --port <puerto>    Puerto TCP local para escucha (por defecto: aleatorio; 3000 en 'serve')
  -H, --host <dir>       Dirección de escucha para 'drop serve' (por defecto: 0.0.0.0 y ::)
  -s, --server <url>     Servidor de señalización (por defecto: {default_srv})
  -o, --out <directorio> Directorio de destino para descargas (por defecto: actual)
  --stdout               Vuelca lo recibido a stdout en vez de a disco (también -o -);
                         los mensajes y el progreso se van a stderr
  --text <texto>         Envía ese texto como message.txt
  --clipboard            Envía el portapapeles como clipboard.txt
  --name <nombre>        Nombre con el que llega lo que entra por stdin
                         (por defecto: stdin). Solo con "drop send -"
  --relay / --no-relay   Fuerza o desactiva la transferencia por el servidor de Relay
  --direct-only          Fuerza conexión TCP directa sin relay (solo en test de velocidad;
                         anula con --no-direct-only)
  --overwrite            Sobrescribe los archivos que ya existan en el destino
                         (por defecto se guarda como "archivo (2).zip"; anula con --no-overwrite)
  --no-resume / --resume No reanuda / reanuda un .part de una descarga cortada
                         (por defecto se reanuda si el emisor confirma el prefijo)
  --only <patrones>      Recibe solo los archivos que casen, separados por comas:
                         "*.jpg" (por nombre, en cualquier carpeta), "fotos/*.jpg"
                         o "fotos/**" (por ruta). Sin distinguir mayúsculas
  --limit <tasa>         Límite de ancho de banda: 500K, 10M, 1.5G (bytes/s; 0 sin límite).
                         Vale para enviar y para recibir
  --no-qr / --qr         Oculta o fuerza mostrar el código QR del enlace
  --once / --no-once     Cierra o mantiene abierto el canal tras la primera descarga
  --expire <duración>    El canal caduca solo pasado ese tiempo: 90s, 10m, 2h
                         (un número suelto son minutos; anula con --no-expire)
  --no-config            Ignora el archivo de configuración guardado (config.json)
  --update               Comprueba y actualiza a la última versión
  --force                Fuerza la reinstalación en 'drop update'
  -y, --yes / --no-yes   Omite o exige confirmación antes de servir/recibir
                         (sin terminal interactiva se acepta automáticamente)
  --allow-unsigned       Permite actualizar a una release sin firma (anteriores a la v0.5.2)
  --skip-verify          Omite firma y hash en 'drop update' (no recomendado)
  -h, --help             Muestra esta ayuda
  -v, --version          Muestra la versión

{BOLD}EL CÓDIGO:{RESET}
  {CYAN}4271-lemon-radar-tiger-orbit{RESET}
  {DIM}El número identifica la sala y es lo único que ve el servidor. Las cuatro
  palabras son el secreto del que sale el cifrado y no salen de tu equipo.
  Al teclearlo da igual usar mayúsculas, espacios en vez de guiones o solo las
  4 primeras letras de cada palabra: 4271-lemo-rada-tige-orbi vale igual.{RESET}

{BOLD}EJEMPLOS:{RESET}
  drop config
  drop config set out ~/Downloads
  drop config set lang es
  drop send video.mp4
  drop send backup.tar --once --expire 10m
  drop send pelicula.mkv --limit 10M
  drop send --text "la clave del wifi es ..."
  drop recv 4271-lemon-radar-tiger-orbit --stdout | pbcopy
  tar czf - proyecto/ | drop send - --name proyecto.tgz
  drop recv 4271-lemon-radar-tiger-orbit -o - | tar xzf -
  drop recv 4271-lemon-radar-tiger-orbit
  drop recv 4271-lemon-radar-tiger-orbit --only "*.jpg,*.png"
  drop recv https://drop.oloxx.dev/#4271-lemon-radar-tiger-orbit
  drop speed
  drop speed 4271-lemon-radar-tiger-orbit
  drop speed 4271-lemon-radar-tiger-orbit -t 10
  drop serve
  drop serve -p 8080 -H 127.0.0.1
  drop update
  drop verify-web https://drop.oloxx.dev
  eval "$(drop completion bash)"        # o zsh; fish y powershell en la ayuda del script
"#
        )
    } else {
        format!(
            r#"
{BOLD}drop{RESET} — full-speed P2P file transfers ({CYAN}v{VERSION}{RESET})

{BOLD}USAGE:{RESET}
  drop send <file1> [file2 ...]         Send one or more files
  drop send <folder>                    Send an entire folder with its directory tree
  drop send --text "..."                Send text without creating a file first
  drop send --clipboard                 Send the current clipboard contents
  ... | drop send -                     Send data read from standard input
  drop recv <code-or-link>              Receive files
  drop recv <code> --stdout             Write received data to standard output
  drop speed [code-or-link]             Measure transfer speed between 2 CLI clients
  drop serve [-p <port>] [-H <addr>]    Run the local web & signaling server
  drop config [subcommand]              Interactive menu and default preferences manager
  drop verify-web [url]                 Verify that a drop web instance matches the repository
  drop update                           Check for and install the latest release
  drop install                          Install drop on this system and add it to PATH
  drop uninstall                        Uninstall drop from this system
  drop completion <shell>               Print shell completions (bash, zsh, fish, powershell)

{BOLD}OPTIONS:{RESET}
  --lang <en|es>         CLI language for this run (default: en)
  -t, --time <seconds>   Duration of each speed test phase (default: 5s)
  -p, --port <port>      Local TCP listening port (default: random; 3000 for 'serve')
  -H, --host <addr>      Listen address for 'drop serve' (default: 0.0.0.0 and ::)
  -s, --server <url>     Signaling server URL (default: {default_srv})
  -o, --out <directory>  Destination directory for downloads (default: current directory)
  --stdout               Write received data to stdout instead of disk (also -o -);
                         messages and progress go to stderr
  --text <text>          Send the given text as message.txt
  --clipboard            Send the clipboard contents as clipboard.txt
  --name <name>          Filename used for stdin data
                         (default: stdin). Only with "drop send -"
  --relay / --no-relay   Force or disable transfer through the relay server
  --direct-only          Force direct TCP without relay (speed test only;
                         override with --no-direct-only)
  --overwrite            Overwrite existing files at destination
                         (default saves as "file (2).zip"; override with --no-overwrite)
  --no-resume / --resume Disable or enable resuming a .part file from an interrupted download
                         (default resumes when sender confirms prefix)
  --only <patterns>      Receive only matching files, comma-separated:
                         "*.jpg" (by name, any folder), "photos/*.jpg"
                         or "photos/**" (by path). Case-insensitive
  --limit <rate>         Bandwidth limit: 500K, 10M, 1.5G (bytes/s; 0 for unlimited).
                         Applies to both send and recv
  --no-qr / --qr         Hide or force displaying the link QR code
  --once / --no-once     Close or keep the channel open after the first download
  --expire <duration>    Automatically expire the channel after this time: 90s, 10m, 2h
                         (a bare number means minutes; override with --no-expire)
  --no-config            Ignore the saved configuration file (config.json)
  --update               Check for and install the latest version
  --force                Force reinstall in 'drop update'
  -y, --yes / --no-yes   Skip or require confirmation before serving/receiving
                         (auto-accepted when stdin is not interactive)
  --allow-unsigned       Allow updating to an unsigned release (older than v0.5.2)
  --skip-verify          Skip signature and hash verification in 'drop update' (not recommended)
  -h, --help             Show this help message
  -v, --version          Show version

{BOLD}THE CODE:{RESET}
  {CYAN}4271-lemon-radar-tiger-orbit{RESET}
  {DIM}The number identifies the room and is the only part the server sees. The four
  words are the secret used for encryption and never leave your machine.
  Case, spaces instead of dashes, or just the first 4 letters of each word all
  work the same: 4271-lemo-rada-tige-orbi is equivalent.{RESET}

{BOLD}EXAMPLES:{RESET}
  drop config
  drop config set out ~/Downloads
  drop config set lang es
  drop send video.mp4
  drop send backup.tar --once --expire 10m
  drop send movie.mkv --limit 10M
  drop send --text "wifi password is ..."
  drop recv 4271-lemon-radar-tiger-orbit --stdout | pbcopy
  tar czf - project/ | drop send - --name project.tgz
  drop recv 4271-lemon-radar-tiger-orbit -o - | tar xzf -
  drop recv 4271-lemon-radar-tiger-orbit
  drop recv 4271-lemon-radar-tiger-orbit --only "*.jpg,*.png"
  drop recv https://drop.oloxx.dev/#4271-lemon-radar-tiger-orbit
  drop speed
  drop speed 4271-lemon-radar-tiger-orbit
  drop speed 4271-lemon-radar-tiger-orbit -t 10
  drop serve
  drop serve -p 8080 -H 127.0.0.1
  drop update
  drop verify-web https://drop.oloxx.dev
  eval "$(drop completion bash)"        # or zsh; fish & powershell instructions in output
"#
        )
    }
}

/// `--expire 10m` -> milliseconds. Accepts `s`, `m`, `h`, `min`, `seg`, `sec`;
/// a bare number means minutes.
pub fn parse_duration(text: &str) -> Result<u64, String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?i)^(\d+(?:\.\d+)?)\s*(s|m|h|min|seg|sec)?$").expect("regex duration")
    });
    let trimmed = text.trim();
    let invalid_msg = || {
        if is_es() {
            format!("Duración no válida: \"{text}\". Ejemplos: 90s, 10m, 2h.")
        } else {
            format!("Invalid duration: \"{text}\". Examples: 90s, 10m, 2h.")
        }
    };
    let Some(caps) = re.captures(trimmed) else {
        return Err(invalid_msg());
    };
    let n: f64 = caps[1].parse().map_err(|_| invalid_msg())?;
    let unit = caps
        .get(2)
        .map(|m| m.as_str().to_ascii_lowercase())
        .unwrap_or_else(|| "m".to_string());
    let factor: f64 = match unit.chars().next() {
        Some('s') => 1000.0,
        Some('h') => 3_600_000.0,
        _ => 60_000.0,
    };
    let ms = (n * factor).round();
    if !ms.is_finite() || ms <= 0.0 {
        return Err(if is_es() {
            format!("La duración tiene que ser mayor que cero: \"{text}\".")
        } else {
            format!("Duration must be greater than zero: \"{text}\".")
        });
    }
    Ok(ms as u64)
}

#[derive(Debug, Clone)]
pub struct Options {
    pub server: String,
    pub out: Option<String>,
    pub time: u64,
    pub port: u16,
    pub port_explicit: bool,
    pub host: Option<String>,
    pub direct_only: bool,
    pub relay: bool,
    pub overwrite: bool,
    pub no_resume: bool,
    pub yes: bool,
    pub once: bool,
    pub expire_ms: Option<u64>,
    pub no_qr: bool,
    pub stdout: bool,
    pub text: Option<String>,
    pub clipboard: bool,
    pub name: Option<String>,
    pub limit: u64,
    pub only: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            server: default_server(),
            out: None,
            time: 5,
            port: 0,
            port_explicit: false,
            host: None,
            direct_only: false,
            relay: false,
            overwrite: false,
            no_resume: false,
            yes: false,
            once: false,
            expire_ms: None,
            no_qr: false,
            stdout: false,
            text: None,
            clipboard: false,
            name: None,
            limit: 0,
            only: Vec::new(),
        }
    }
}

impl Options {
    /// Builds initial options applying `config.json` and environment variables
    /// (`DROP_SERVER` takes precedence over `config.server`).
    pub fn from_config(cfg: &Config) -> Self {
        let mut opts = Self::default();

        let (srv, origin) = effective_server(cfg);
        if origin == crate::config::ValueOrigin::Config {
            match validate_server_url(&srv) {
                Ok(clean) => opts.server = clean,
                Err(err) => {
                    if is_es() {
                        eprintln!("  {YELLOW}Aviso en config.json (server): {err}{RESET}");
                    } else {
                        eprintln!("  {YELLOW}Warning in config.json (server): {err}{RESET}");
                    }
                }
            }
        } else {
            opts.server = srv;
        }

        if let Some(ref out) = cfg.out {
            let trimmed = out.trim();
            if !trimmed.is_empty() && trimmed != "-" {
                opts.out = Some(expand_tilde(trimmed));
            }
        }
        if let Some(secs) = cfg.speed_time
            && secs > 0
        {
            opts.time = secs;
        }
        if let Some(port) = cfg.port {
            opts.port = port;
        }
        if let Some(v) = cfg.direct_only {
            opts.direct_only = v;
        }
        if let Some(v) = cfg.relay {
            opts.relay = v;
        }
        if let Some(v) = cfg.overwrite {
            opts.overwrite = v;
        }
        if let Some(v) = cfg.no_resume {
            opts.no_resume = v;
        }
        if let Some(v) = cfg.yes {
            opts.yes = v;
        }
        if let Some(v) = cfg.once {
            opts.once = v;
        }
        if let Some(v) = cfg.no_qr {
            opts.no_qr = v;
        }
        if let Some(ref raw_limit) = cfg.limit {
            match parse_rate(raw_limit) {
                Ok(rate) => opts.limit = rate,
                Err(err) => {
                    if is_es() {
                        eprintln!("  {YELLOW}Aviso en config.json (limit): {err}{RESET}");
                    } else {
                        eprintln!("  {YELLOW}Warning in config.json (limit): {err}{RESET}");
                    }
                }
            }
        }
        if let Some(ref raw_expire) = cfg.expire {
            match parse_duration(raw_expire) {
                Ok(ms) => opts.expire_ms = Some(ms),
                Err(err) => {
                    if is_es() {
                        eprintln!("  {YELLOW}Aviso en config.json (expire): {err}{RESET}");
                    } else {
                        eprintln!("  {YELLOW}Warning in config.json (expire): {err}{RESET}");
                    }
                }
            }
        }
        opts
    }
}

fn has_no_config_flag(argv: &[String]) -> bool {
    for arg in argv {
        if arg == "--" {
            break;
        }
        if arg == "--no-config" {
            return true;
        }
    }
    false
}

fn die_msg(msg: &str) -> ! {
    eprintln!("\n{RED}{msg}{RESET}\n");
    process::exit(1);
}

fn die_with_help(msg: &str) -> ! {
    if is_es() {
        eprintln!(
            "\n{RED}{msg}{RESET}\n  Usa {CYAN}drop --help{RESET} para ver las opciones disponibles.\n"
        );
    } else {
        eprintln!(
            "\n{RED}{msg}{RESET}\n  Run {CYAN}drop --help{RESET} to see available options.\n"
        );
    }
    process::exit(1);
}

pub async fn run_cli(argv: Vec<String>) {
    let exec_path = env::current_exe().unwrap_or_else(|_| PathBuf::from("drop"));

    // Clean up previous binary left over from a Windows self-update (`.old`).
    let old_exe = PathBuf::from(format!("{}.old", exec_path.to_string_lossy()));
    if old_exe.exists() {
        let _ = std::fs::remove_file(&old_exe);
    }

    // Initialize CLI language before printing help, errors, or subcommand output.
    // Precedence: --lang <en|es> > DROP_LANG > config.json (unless --no-config) > en.
    let no_cfg = has_no_config_flag(&argv);
    let peek_cfg = peek_active_config(no_cfg);
    let (base_lang, _) = effective_lang(&peek_cfg);
    set_lang(base_lang);

    let mut filtered_argv = Vec::with_capacity(argv.len());
    let mut cli_lang_raw: Option<String> = None;
    {
        let mut idx = 0;
        let mut after_sep = false;
        while idx < argv.len() {
            let arg = argv[idx].as_str();
            if after_sep {
                filtered_argv.push(argv[idx].clone());
                idx += 1;
                continue;
            }
            if arg == "--" {
                after_sep = true;
                filtered_argv.push(argv[idx].clone());
                idx += 1;
                continue;
            }
            if arg == "--lang" {
                if idx + 1 >= argv.len() {
                    die_msg(t("--lang requires a value.", "--lang necesita un valor."));
                }
                cli_lang_raw = Some(argv[idx + 1].clone());
                idx += 2;
                continue;
            }
            if let Some(val) = arg.strip_prefix("--lang=") {
                if val.is_empty() {
                    die_msg(t("--lang requires a value.", "--lang necesita un valor."));
                }
                cli_lang_raw = Some(val.to_string());
                idx += 1;
                continue;
            }
            filtered_argv.push(argv[idx].clone());
            idx += 1;
        }
    }
    if let Some(raw_lang) = cli_lang_raw {
        match parse_lang(&raw_lang) {
            Ok(l) => set_lang(l),
            Err(err) => die_msg(&err),
        }
    }
    let argv = filtered_argv;

    if argv.iter().any(|a| a == "-v" || a == "--version") {
        println!("drop v{VERSION}");
        return;
    }

    if argv.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}", format_help());
        return;
    }

    let manager = package_manager_of(&exec_path);
    let managed = |what_en: &str, what_es: &str, cmd: &str, mgr_name: &str| {
        if is_es() {
            println!(
                "\n  {YELLOW}Este drop lo instaló {mgr_name}:{RESET} para {what_es}, usa {CYAN}{cmd}{RESET}\n"
            );
        } else {
            println!(
                "\n  {YELLOW}This drop was installed via {mgr_name}:{RESET} to {what_en}, run {CYAN}{cmd}{RESET}\n"
            );
        }
    };

    if argv.first().map(String::as_str) == Some("install") {
        if let Some(mgr) = manager {
            if is_es() {
                println!("\n  {GREEN}✔ Ya está instalado con {}. {RESET}\n", mgr.name);
            } else {
                println!("\n  {GREEN}✔ Already installed via {}. {RESET}\n", mgr.name);
            }
            return;
        }
        let code = crate::commands::install::run_install(false);
        if code != 0 {
            process::exit(code);
        }
        return;
    }

    if argv.first().map(String::as_str) == Some("uninstall") {
        if let Some(mgr) = manager {
            managed("uninstall it", "desinstalarlo", mgr.uninstall, mgr.name);
            return;
        }
        let code = crate::commands::uninstall::run_uninstall();
        if code != 0 {
            process::exit(code);
        }
        return;
    }

    if argv.first().map(String::as_str) == Some("completion") {
        let shell = argv.get(1).map(String::as_str);
        match completion_script(shell) {
            Ok(script) => {
                print!("{script}");
                return;
            }
            Err(err) => {
                if is_es() {
                    eprintln!(
                        "\n{RED}{err}{RESET}\n  Uso: drop completion <{}>\n",
                        SHELLS.join("|")
                    );
                } else {
                    eprintln!(
                        "\n{RED}{err}{RESET}\n  Usage: drop completion <{}>\n",
                        SHELLS.join("|")
                    );
                }
                process::exit(1);
            }
        }
    }

    if argv.first().map(String::as_str) == Some("config") {
        let code = crate::commands::config::run_config(&argv[1..]);
        if code != 0 {
            process::exit(code);
        }
        return;
    }

    if argv.first().map(String::as_str) == Some("verify-web") {
        let mut raw_url: Option<String> = None;
        let mut no_config = false;
        for arg in &argv[1..] {
            if arg == "--no-config" {
                no_config = true;
            } else if arg.starts_with('-') {
                die_with_help(&if is_es() {
                    format!("Opción desconocida: {arg}")
                } else {
                    format!("Unknown option: {arg}")
                });
            } else if raw_url.is_none() {
                raw_url = Some(arg.clone());
            }
        }
        let cfg = load_active_config(no_config);
        let url = raw_url.unwrap_or_else(|| effective_server(&cfg).0);
        let code = crate::commands::verify_web::run_verify_web(&url, VERSION).await;
        if code != 0 {
            process::exit(code);
        }
        return;
    }

    if argv.first().map(String::as_str) == Some("update") || argv.iter().any(|a| a == "--update") {
        const UPDATE_FLAGS: &[&str] = &["--update", "--force", "--skip-verify", "--allow-unsigned"];
        for arg in &argv {
            if arg.starts_with('-') && !UPDATE_FLAGS.contains(&arg.as_str()) {
                die_with_help(&if is_es() {
                    format!("Opción desconocida para update: {arg}")
                } else {
                    format!("Unknown option for update: {arg}")
                });
            }
        }
        if let Some(mgr) = manager {
            managed("update it", "actualizarlo", mgr.upgrade, mgr.name);
            return;
        }
        let mut uopts = crate::commands::update::UpdateOptions::default();
        for arg in argv {
            match arg.as_str() {
                "update" | "--update" => {}
                "--force" => uopts.force = true,
                "--allow-unsigned" => uopts.allow_unsigned = true,
                "--skip-verify" => uopts.skip_verify = true,
                other if other.starts_with('-') => die_with_help(&if is_es() {
                    format!("Opción desconocida: {other}")
                } else {
                    format!("Unknown option: {other}")
                }),
                other => die_with_help(&if is_es() {
                    format!("Argumento inesperado en update: {other}")
                } else {
                    format!("Unexpected argument for update: {other}")
                }),
            }
        }
        let code = crate::commands::update::run_update(
            uopts,
            crate::verifyweb::DEFAULT_REPO,
            VERSION,
            PUBLIC_KEY,
        )
        .await;
        if code != 0 {
            process::exit(code);
        }
        return;
    }

    if argv.is_empty() {
        let is_drop_bin = env::current_exe()
            .ok()
            .map(|p| {
                let stem_ok = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(|n| matches!(n.to_ascii_lowercase().as_str(), "drop" | "drop.exe"))
                    .unwrap_or(false);
                (stem_ok, p)
            })
            .map(|(stem_ok, p)| {
                stem_ok
                    && std::io::IsTerminal::is_terminal(&std::io::stdin())
                    && manager.is_none()
                    && !crate::commands::install::is_installed(&p)
            })
            .unwrap_or(false);
        if is_drop_bin {
            let code = crate::commands::install::run_install(true);
            if code != 0 {
                process::exit(code);
            }
            return;
        }
        println!("{}", format_help());
        return;
    }

    let cfg = load_active_config(has_no_config_flag(&argv));
    let mut options = Options::from_config(&cfg);
    let mut clean_args = Vec::new();
    let mut i = 0;

    let require_val = |idx: usize, flag: &str| -> String {
        if idx >= argv.len() {
            die_msg(&if is_es() {
                format!("{flag} necesita un valor.")
            } else {
                format!("{flag} requires a value.")
            });
        }
        argv[idx].clone()
    };

    while i < argv.len() {
        let arg = argv[i].as_str();
        if arg == "--" {
            clean_args.extend(argv[i + 1..].iter().cloned());
            break;
        } else if arg == "--no-config" {
            i += 1;
        } else if arg == "-s" || arg == "--server" {
            options.server = require_val(i + 1, arg);
            i += 2;
        } else if arg == "-o" || arg == "--out" {
            let val = require_val(i + 1, arg);
            if val == "-" {
                options.out = None;
                options.stdout = true;
            } else {
                options.out = Some(val);
                options.stdout = false;
            }
            i += 2;
        } else if arg == "--stdout" {
            options.stdout = true;
            i += 1;
        } else if arg == "--text" {
            options.text = Some(require_val(i + 1, arg));
            i += 2;
        } else if arg == "--clipboard" {
            options.clipboard = true;
            i += 1;
        } else if arg == "--name" {
            let val = require_val(i + 1, arg);
            if val.is_empty() {
                die_msg(t(
                    "--name requires a filename.",
                    "--name necesita el nombre del archivo.",
                ));
            }
            options.name = Some(val);
            i += 2;
        } else if arg == "-p" || arg == "--port" {
            let raw = require_val(i + 1, arg);
            let bad_port_msg = || {
                if is_es() {
                    format!("Puerto no válido: \"{raw}\". Debe ser un entero entre 0 y 65535.")
                } else {
                    format!("Invalid port: \"{raw}\". Must be an integer between 0 and 65535.")
                }
            };
            let port: u16 = if raw.bytes().all(|b| b.is_ascii_digit()) {
                raw.parse().unwrap_or_else(|_| die_msg(&bad_port_msg()))
            } else {
                die_msg(&bad_port_msg())
            };
            options.port = port;
            options.port_explicit = true;
            i += 2;
        } else if arg == "-H" || arg == "--host" {
            let val = require_val(i + 1, arg);
            if val.is_empty() {
                die_msg(t(
                    "--host requires an IP address.",
                    "--host necesita una dirección IP.",
                ));
            }
            options.host = Some(val);
            i += 2;
        } else if arg == "-t" || arg == "--time" {
            let raw = require_val(i + 1, arg);
            let secs: u64 = if !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit()) {
                raw.parse().unwrap_or(0)
            } else {
                0
            };
            if secs == 0 {
                die_msg(&if is_es() {
                    format!(
                        "Duración no válida para -t/--time: \"{raw}\". Debe ser un entero positivo en segundos."
                    )
                } else {
                    format!(
                        "Invalid duration for -t/--time: \"{raw}\". Must be a positive integer in seconds."
                    )
                });
            }
            options.time = secs;
            i += 2;
        } else if arg == "--direct-only" {
            options.direct_only = true;
            i += 1;
        } else if arg == "--no-direct-only" {
            options.direct_only = false;
            i += 1;
        } else if arg == "--relay" {
            options.relay = true;
            i += 1;
        } else if arg == "--no-relay" {
            options.relay = false;
            i += 1;
        } else if arg == "--overwrite" {
            options.overwrite = true;
            i += 1;
        } else if arg == "--no-overwrite" {
            options.overwrite = false;
            i += 1;
        } else if arg == "--no-resume" {
            options.no_resume = true;
            i += 1;
        } else if arg == "--resume" {
            options.no_resume = false;
            i += 1;
        } else if arg == "--only" {
            let raw = require_val(i + 1, arg);
            let patterns = parse_patterns(&raw);
            if patterns.is_empty() {
                die_msg(t(
                    "--only requires at least one pattern, such as \"*.jpg\" or \"photos/**\".",
                    "--only necesita al menos un patrón, como \"*.jpg\" o \"fotos/**\".",
                ));
            }
            options.only.extend(patterns);
            i += 2;
        } else if arg == "--once" {
            options.once = true;
            i += 1;
        } else if arg == "--no-once" {
            options.once = false;
            i += 1;
        } else if arg == "--no-qr" {
            options.no_qr = true;
            i += 1;
        } else if arg == "--qr" {
            options.no_qr = false;
            i += 1;
        } else if arg == "--limit" {
            let raw = require_val(i + 1, arg);
            if raw.trim() == "0" {
                options.limit = 0;
            } else {
                match parse_rate(&raw) {
                    Ok(rate) => options.limit = rate,
                    Err(msg) => die_msg(&msg),
                }
            }
            i += 2;
        } else if arg == "--expire" {
            let raw = require_val(i + 1, arg);
            match parse_duration(&raw) {
                Ok(ms) => options.expire_ms = Some(ms),
                Err(msg) => die_msg(&msg),
            }
            i += 2;
        } else if arg == "--no-expire" {
            options.expire_ms = None;
            i += 1;
        } else if arg == "-y" || arg == "--yes" {
            options.yes = true;
            i += 1;
        } else if arg == "--no-yes" {
            options.yes = false;
            i += 1;
        } else if arg.starts_with('-') && arg != "-" {
            die_with_help(&if is_es() {
                format!("Opción desconocida: {arg}")
            } else {
                format!("Unknown option: {arg}")
            });
        } else {
            clean_args.push(argv[i].clone());
            i += 1;
        }
    }

    if clean_args.is_empty() && options.text.is_none() && !options.clipboard {
        die_with_help(t(
            "Missing command, file, or code.",
            "Falta la orden, archivo o código.",
        ));
    }

    // Silent background auto-update (at most once every 24h, never blocks or writes to stdout).
    let auto_update = if effective_auto_update(&cfg).0 {
        crate::commands::update::spawn_auto_update(
            &exec_path,
            manager,
            crate::verifyweb::DEFAULT_REPO,
            VERSION,
            PUBLIC_KEY,
        )
    } else {
        None
    };

    let code = if clean_args.is_empty() {
        crate::commands::send::run_send(&[], options).await
    } else {
        let command = &clean_args[0];
        let rest = &clean_args[1..];
        match command.as_str() {
            "send" => {
                if rest.is_empty() && options.text.is_none() && !options.clipboard {
                    die_with_help(t(
                        "Missing file or folder to send (or use --text / --clipboard).",
                        "Falta el archivo o carpeta a enviar (o usa --text / --clipboard).",
                    ));
                }
                crate::commands::send::run_send(rest, options).await
            }
            "recv" | "get" => {
                if rest.is_empty() {
                    die_with_help(t("Missing code to receive.", "Falta el código para recibir."));
                }
                crate::commands::recv::run_recv(&rest.join(" "), options).await
            }
            "speed" | "test" => {
                if rest.is_empty() {
                    crate::commands::speed::run_speed_host(options).await
                } else {
                    crate::commands::speed::run_speed_guest(&rest.join(" "), options).await
                }
            }
            "serve" => {
                if !rest.is_empty() {
                    die_with_help(&if is_es() {
                        format!("Argumento inesperado en serve: {}", rest.join(" "))
                    } else {
                        format!("Unexpected argument for serve: {}", rest.join(" "))
                    });
                }
                let port = if options.port_explicit {
                    options.port
                } else {
                    cfg.serve_port.unwrap_or(3000)
                };
                let host = options.host.as_deref().or(cfg.serve_host.as_deref());
                crate::commands::serve::run_serve(host, port).await
            }
            _ => {
                if Path::new(command).exists() {
                    crate::commands::send::run_send(&clean_args, options).await
                } else {
                    crate::commands::recv::run_recv(&clean_args.join(" "), options).await
                }
            }
        }
    };

    if let Some(handle) = auto_update {
        handle.finish_and_notify().await;
    }

    if code != 0 {
        process::exit(code);
    }
}
