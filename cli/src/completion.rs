// Shell completion scripts: `drop completion bash|zsh|fish|powershell`.

use crate::commands::config::CONFIG_SUBCOMMANDS;
use crate::config::CONFIG_KEY_NAMES;
use crate::i18n::{is_es, t};

pub const COMMANDS: &[(&str, &str, &str)] = &[
    ("send", "Send files, folders, or stdin (-)", "Envía archivos, carpetas o stdin (-)"),
    ("recv", "Receive with a code or link", "Recibe con un código o enlace"),
    ("speed", "Measure speed between two CLI clients", "Mide la velocidad entre dos CLI"),
    ("serve", "Run the local web & signaling server", "Levanta el servidor web y de señalización local"),
    ("config", "Interactive menu and default preferences manager", "Menú interactivo y gestión de preferencias por defecto"),
    ("update", "Install the latest release", "Instala la última versión"),
    ("install", "Install drop on this system", "Instala drop en el sistema"),
    ("uninstall", "Uninstall drop", "Desinstala drop"),
    ("completion", "Print shell completion script", "Imprime el autocompletado de un shell"),
    ("verify-web", "Verify that a web instance matches the repository", "Comprueba que la web sirve el código del repositorio"),
];

pub struct FlagSpec {
    pub flag: &'static str,
    pub cmds: &'static [&'static str],
    pub desc_en: &'static str,
    pub desc_es: &'static str,
    pub arg: Option<&'static str>,
}

impl FlagSpec {
    fn desc(&self) -> &'static str {
        t(self.desc_en, self.desc_es)
    }
}

pub const FLAGS: &[FlagSpec] = &[
    FlagSpec { flag: "--lang", cmds: &[], desc_en: "CLI language (en, es)", desc_es: "Idioma del CLI (en, es)", arg: Some("lang") },
    FlagSpec { flag: "--server", cmds: &[], desc_en: "Signaling server URL", desc_es: "Servidor de señalización", arg: Some("url") },
    FlagSpec { flag: "-s", cmds: &[], desc_en: "Signaling server URL", desc_es: "Servidor de señalización", arg: Some("url") },
    FlagSpec { flag: "--no-config", cmds: &[], desc_en: "Ignore config.json", desc_es: "Ignora config.json", arg: None },
    FlagSpec { flag: "--out", cmds: &["recv"], desc_en: "Destination folder (- for stdout)", desc_es: "Carpeta de destino (- es stdout)", arg: Some("dir") },
    FlagSpec { flag: "-o", cmds: &["recv"], desc_en: "Destination folder (- for stdout)", desc_es: "Carpeta de destino (- es stdout)", arg: Some("dir") },
    FlagSpec { flag: "--stdout", cmds: &["recv"], desc_en: "Write received data to stdout", desc_es: "Vuelca lo recibido a stdout", arg: None },
    FlagSpec { flag: "--overwrite", cmds: &["recv"], desc_en: "Overwrite existing files", desc_es: "Sobrescribe lo que ya exista", arg: None },
    FlagSpec { flag: "--no-overwrite", cmds: &["recv"], desc_en: "Do not overwrite existing files", desc_es: "No sobrescribe archivos existentes", arg: None },
    FlagSpec { flag: "--no-resume", cmds: &["recv"], desc_en: "Do not resume a .part file", desc_es: "No reanuda un .part", arg: None },
    FlagSpec { flag: "--resume", cmds: &["recv"], desc_en: "Resume a .part file if present", desc_es: "Reanuda un .part si existe", arg: None },
    FlagSpec { flag: "--only", cmds: &["recv"], desc_en: "Only matching files (*.jpg,photos/**)", desc_es: "Solo los archivos que casen (*.jpg,fotos/**)", arg: Some("text") },
    FlagSpec { flag: "--text", cmds: &["send"], desc_en: "Send text as message.txt", desc_es: "Envía ese texto como message.txt", arg: Some("text") },
    FlagSpec { flag: "--clipboard", cmds: &["send"], desc_en: "Send clipboard contents", desc_es: "Envía el portapapeles", arg: None },
    FlagSpec { flag: "--name", cmds: &["send"], desc_en: "Filename for stdin input", desc_es: "Nombre para lo que viene de stdin", arg: Some("text") },
    FlagSpec { flag: "--once", cmds: &["send"], desc_en: "Close after first download", desc_es: "Cierra tras la primera descarga", arg: None },
    FlagSpec { flag: "--no-once", cmds: &["send"], desc_en: "Keep channel open after download", desc_es: "Mantiene abierto el canal tras descargar", arg: None },
    FlagSpec { flag: "--expire", cmds: &["send"], desc_en: "Expire after duration (90s, 10m, 2h)", desc_es: "Caduca pasado ese tiempo (90s, 10m, 2h)", arg: Some("text") },
    FlagSpec { flag: "--no-expire", cmds: &["send"], desc_en: "Disable configured expiry", desc_es: "Desactiva la caducidad configurada", arg: None },
    FlagSpec { flag: "--no-qr", cmds: &["send"], desc_en: "Hide QR code", desc_es: "No pinta el QR", arg: None },
    FlagSpec { flag: "--qr", cmds: &["send"], desc_en: "Show QR code even if hidden in config", desc_es: "Muestra el QR aunque esté oculto en config", arg: None },
    FlagSpec { flag: "--yes", cmds: &["send", "recv", "config"], desc_en: "Skip confirmation prompts", desc_es: "No pide confirmación", arg: None },
    FlagSpec { flag: "-y", cmds: &["send", "recv", "config"], desc_en: "Skip confirmation prompts", desc_es: "No pide confirmación", arg: None },
    FlagSpec { flag: "--no-yes", cmds: &["send", "recv"], desc_en: "Require confirmation even if set in config", desc_es: "Exige confirmación aunque esté en config", arg: None },
    FlagSpec { flag: "--port", cmds: &["send", "speed", "serve"], desc_en: "Local TCP port", desc_es: "Puerto TCP local", arg: Some("text") },
    FlagSpec { flag: "-p", cmds: &["send", "speed", "serve"], desc_en: "Local TCP port", desc_es: "Puerto TCP local", arg: Some("text") },
    FlagSpec { flag: "--host", cmds: &["serve"], desc_en: "Listen address", desc_es: "Dirección de escucha", arg: Some("text") },
    FlagSpec { flag: "-H", cmds: &["serve"], desc_en: "Listen address", desc_es: "Dirección de escucha", arg: Some("text") },
    FlagSpec { flag: "--limit", cmds: &["send", "recv"], desc_en: "Bandwidth limit (500K, 10M, 0)", desc_es: "Límite de ancho de banda (500K, 10M, 0)", arg: Some("text") },
    FlagSpec { flag: "--relay", cmds: &["send", "recv", "speed"], desc_en: "Force server relay", desc_es: "Fuerza el relay por el servidor", arg: None },
    FlagSpec { flag: "--no-relay", cmds: &["send", "recv", "speed"], desc_en: "Disable forced relay from config", desc_es: "No fuerza el relay aunque esté en config", arg: None },
    FlagSpec { flag: "--direct-only", cmds: &["speed"], desc_en: "Direct TCP only", desc_es: "Solo TCP directo", arg: None },
    FlagSpec { flag: "--no-direct-only", cmds: &["speed"], desc_en: "Allow relay fallback in speed test", desc_es: "Permite fallback a relay en speed", arg: None },
    FlagSpec { flag: "--time", cmds: &["speed"], desc_en: "Seconds per phase", desc_es: "Segundos por fase", arg: Some("text") },
    FlagSpec { flag: "-t", cmds: &["speed"], desc_en: "Seconds per phase", desc_es: "Segundos por fase", arg: Some("text") },
    FlagSpec { flag: "--force", cmds: &["update"], desc_en: "Reinstall even if up to date", desc_es: "Reinstala aunque esté al día", arg: None },
    FlagSpec { flag: "--allow-unsigned", cmds: &["update"], desc_en: "Allow unsigned release", desc_es: "Acepta una release sin firma", arg: None },
    FlagSpec { flag: "--skip-verify", cmds: &["update"], desc_en: "Skip signature and hash (not recommended)", desc_es: "Sin firma ni hash (no recomendado)", arg: None },
    FlagSpec { flag: "--update", cmds: &[], desc_en: "Same as \"drop update\"", desc_es: "Igual que \"drop update\"", arg: None },
    FlagSpec { flag: "--help", cmds: &[], desc_en: "Show help", desc_es: "Muestra la ayuda", arg: None },
    FlagSpec { flag: "-h", cmds: &[], desc_en: "Show help", desc_es: "Muestra la ayuda", arg: None },
    FlagSpec { flag: "--version", cmds: &[], desc_en: "Show version", desc_es: "Muestra la versión", arg: None },
    FlagSpec { flag: "-v", cmds: &[], desc_en: "Show version", desc_es: "Muestra la versión", arg: None },
];

pub const SHELLS: &[&str] = &["bash", "zsh", "fish", "powershell"];
const LANG_VALUES: &str = "en es";

fn cmd_desc(c: &(&'static str, &'static str, &'static str)) -> &'static str {
    t(c.1, c.2)
}

fn flags_for(cmd: &str) -> Vec<&'static FlagSpec> {
    FLAGS
        .iter()
        .filter(|f| f.cmds.is_empty() || f.cmds.contains(&cmd))
        .collect()
}

fn long_flags(list: &[&'static FlagSpec]) -> String {
    list.iter()
        .map(|f| f.flag)
        .filter(|s| s.starts_with("--"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn bash() -> String {
    let cmds = COMMANDS.iter().map(|(c, _, _)| *c).collect::<Vec<_>>().join(" ");
    let per_cmd = COMMANDS
        .iter()
        .map(|(c, _, _)| format!("    {c}) flags=\"{}\" ;;", long_flags(&flags_for(c))))
        .collect::<Vec<_>>()
        .join("\n");
    let shells_w = SHELLS.join(" ");
    let cfg_subs_w = CONFIG_SUBCOMMANDS.join(" ");
    let cfg_keys_w = CONFIG_KEY_NAMES.join(" ");
    let root_flags = long_flags(&flags_for(""));
    let header = t(
        "# drop: bash completion. Load it with:",
        "# drop: autocompletado para bash. Cárgalo con:",
    );

    format!(
        r#"{header}
#   eval "$(drop completion bash)"
_drop() {{
  local cur prev cmd flags i
  COMPREPLY=()
  cur="${{COMP_WORDS[COMP_CWORD]}}"
  prev="${{COMP_WORDS[COMP_CWORD-1]}}"
  cmd=""
  for ((i = 1; i < COMP_CWORD; i++)); do
    case "${{COMP_WORDS[i]}}" in
      -*) ;;
      *) cmd="${{COMP_WORDS[i]}}"; break ;;
    esac
  done
  case "$prev" in
    -o|--out) COMPREPLY=( $(compgen -d -- "$cur") ); return ;;
    --lang) COMPREPLY=( $(compgen -W "{LANG_VALUES}" -- "$cur") ); return ;;
    -s|--server|--text|--name|--expire|--limit|--only|-p|--port|-H|--host|-t|--time) return ;;
    completion) COMPREPLY=( $(compgen -W "{shells_w}" -- "$cur") ); return ;;
    config) COMPREPLY=( $(compgen -W "{cfg_subs_w}" -- "$cur") ); return ;;
    get|set|unset)
      if [[ "$cmd" == "config" ]]; then
        COMPREPLY=( $(compgen -W "{cfg_keys_w}" -- "$cur") )
        return
      fi
      ;;
  esac
  if [[ -z "$cmd" ]]; then
    if [[ "$cur" == -* ]]; then
      COMPREPLY=( $(compgen -W "{root_flags}" -- "$cur") )
    else
      COMPREPLY=( $(compgen -W "{cmds}" -- "$cur") $(compgen -f -- "$cur") )
    fi
    return
  fi
  case "$cmd" in
{per_cmd}
    *) flags="" ;;
  esac
  if [[ "$cur" == -* ]]; then
    COMPREPLY=( $(compgen -W "$flags" -- "$cur") )
  elif [[ "$cmd" == "send" ]]; then
    COMPREPLY=( $(compgen -f -- "$cur") )
  fi
}}
complete -o filenames -F _drop drop
"#
    )
}

fn zsh() -> String {
    let cmd_lines = COMMANDS
        .iter()
        .map(|item| format!("    '{}:{}'", item.0, cmd_desc(item).replace('\'', "'\\''")))
        .collect::<Vec<_>>()
        .join("\n");
    let dir_label = t("folder", "carpeta");
    let file_label = t("file", "archivo");
    let cmd_label = t("command", "orden");
    let subcmd_label = t("subcommand", "subcomando");
    let key_label = t("key", "clave");
    let flag_line = |f: &FlagSpec| -> String {
        let desc: String = f
            .desc()
            .chars()
            .map(|ch| if matches!(ch, '[' | ']' | ':') { ' ' } else { ch })
            .collect();
        match f.arg {
            Some("dir") => format!("'{}[{desc}]:{dir_label}:_directories'", f.flag),
            Some("lang") => format!("'{}[{desc}]:lang:({LANG_VALUES})'", f.flag),
            Some(arg) => format!("'{}[{desc}]:{arg}:'", f.flag),
            None => format!("'{}[{desc}]'", f.flag),
        }
    };
    let shells_list = SHELLS.join(" ");
    let cfg_subs_list = CONFIG_SUBCOMMANDS.join(" ");
    let cfg_keys_list = CONFIG_KEY_NAMES.join(" ");
    let per_cmd = COMMANDS
        .iter()
        .map(|(c, _, _)| {
            let fl = flags_for(c)
                .into_iter()
                .map(flag_line)
                .collect::<Vec<_>>()
                .join(" \\\n        ");
            let extra = match *c {
                "send" => format!(" \\\n        '*:{file_label}:_files'"),
                "completion" => format!(" \\\n        '1:shell:({shells_list})'"),
                "config" => format!(
                    " \\\n        '1:{subcmd_label}:({cfg_subs_list})' \\\n        '2:{key_label}:({cfg_keys_list})'"
                ),
                _ => String::new(),
            };
            format!("    {c})\n      _arguments -s \\\n        {fl}{extra}\n      ;;")
        })
        .collect::<Vec<_>>()
        .join("\n");

    let header1 = t(
        "# drop: zsh completion. Load it with:",
        "# drop: autocompletado para zsh. Cárgalo con:",
    );
    let header2 = t(
        "# or save it as _drop in a directory on your $fpath.",
        "# o guárdalo como _drop en un directorio de $fpath.",
    );

    format!(
        r#"#compdef drop
{header1}
#   eval "$(drop completion zsh)"
{header2}
_drop() {{
  local -a cmds
  cmds=(
{cmd_lines}
  )
  if (( CURRENT == 2 )); then
    _describe '{cmd_label}' cmds
    _files
    return
  fi
  case "${{words[2]}}" in
{per_cmd}
  esac
}}
compdef _drop drop
"#
    )
}

fn fish() -> String {
    let mut lines = vec![
        t(
            "# drop: fish completion. Save it to ~/.config/fish/completions/drop.fish:",
            "# drop: autocompletado para fish. Guárdalo en ~/.config/fish/completions/drop.fish:",
        )
        .to_string(),
        "#   drop completion fish > ~/.config/fish/completions/drop.fish".to_string(),
        "complete -c drop -f".to_string(),
    ];
    let cmd_names = COMMANDS.iter().map(|(c, _, _)| *c).collect::<Vec<_>>().join(" ");
    let no_cmd = format!("-n \"not __fish_seen_subcommand_from {cmd_names}\"");
    for item in COMMANDS {
        lines.push(format!(
            "complete -c drop {no_cmd} -a {} -d '{}'",
            item.0,
            cmd_desc(item).replace('\'', "\\'")
        ));
    }
    lines.push("complete -c drop -n \"__fish_seen_subcommand_from send\" -F".to_string());
    lines.push(format!(
        "complete -c drop -n \"__fish_seen_subcommand_from completion\" -a \"{}\"",
        SHELLS.join(" ")
    ));
    lines.push(format!(
        "complete -c drop -n \"__fish_seen_subcommand_from config; and not __fish_seen_subcommand_from {}\" -a \"{}\"",
        CONFIG_SUBCOMMANDS.join(" "),
        CONFIG_SUBCOMMANDS.join(" ")
    ));
    lines.push(format!(
        "complete -c drop -n \"__fish_seen_subcommand_from config; and __fish_seen_subcommand_from get set unset\" -a \"{}\"",
        CONFIG_KEY_NAMES.join(" ")
    ));
    for f in FLAGS {
        let cond = if f.cmds.is_empty() {
            String::new()
        } else {
            format!("-n \"__fish_seen_subcommand_from {}\"", f.cmds.join(" "))
        };
        let opt = if let Some(long) = f.flag.strip_prefix("--") {
            format!("-l {long}")
        } else {
            format!("-s {}", &f.flag[1..])
        };
        let req = match f.arg {
            Some("dir") => " -r -a \"(__fish_complete_directories)\"",
            Some("lang") => " -r -a \"en es\"",
            Some(_) => " -r",
            None => "",
        };
        let raw = format!(
            "complete -c drop {cond} {opt}{req} -d '{}'",
            f.desc().replace('\'', "\\'")
        );
        let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        lines.push(collapsed);
    }
    format!("{}\n", lines.join("\n"))
}

fn powershell() -> String {
    let cmds = COMMANDS
        .iter()
        .map(|item| {
            format!(
                "    @{{ n = '{}'; d = '{}' }}",
                item.0,
                cmd_desc(item).replace('\'', "''")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let flags = FLAGS
        .iter()
        .map(|f| {
            let cs = f
                .cmds
                .iter()
                .map(|x| format!("'{x}'"))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "    @{{ n = '{}'; c = @({cs}); d = '{}' }}",
                f.flag,
                f.desc().replace('\'', "''")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let shells_joined = SHELLS.join("','");
    let cfg_subs_joined = CONFIG_SUBCOMMANDS.join("','");
    let cfg_keys_joined = CONFIG_KEY_NAMES.join("','");
    let header1 = t(
        "# drop: PowerShell completion. Load it with:",
        "# drop: autocompletado para PowerShell. Cárgalo con:",
    );
    let header2 = t(
        "# or add that line to your $PROFILE.",
        "# o añade esa línea a tu $PROFILE.",
    );

    format!(
        r#"{header1}
#   drop completion powershell | Out-String | Invoke-Expression
{header2}
Register-ArgumentCompleter -Native -CommandName drop -ScriptBlock {{
  param($wordToComplete, $commandAst, $cursorPosition)
  $cmds = @(
{cmds}
  )
  $flags = @(
{flags}
  )
  $words = $commandAst.CommandElements | Select-Object -Skip 1 | ForEach-Object {{ $_.ToString() }}
  $cmd = $words | Where-Object {{ $_ -notlike '-*' }} | Select-Object -First 1
  if ($cmd -eq 'completion') {{
    '{shells_joined}' -split ',' | Where-Object {{ $_ -like "$wordToComplete*" }} | ForEach-Object {{
      [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
    }}
    return
  }}
  if ($cmd -eq 'config' -and $wordToComplete -notlike '-*') {{
    $nonFlags = @($words | Where-Object {{ $_ -notlike '-*' }})
    if ($nonFlags.Count -le 2 -and ($nonFlags.Count -eq 1 -or $wordToComplete)) {{
      '{cfg_subs_joined}' -split ',' | Where-Object {{ $_ -like "$wordToComplete*" }} | ForEach-Object {{
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
      }}
      return
    }}
    if ($nonFlags.Count -ge 2 -and @('get','set','unset') -contains $nonFlags[1]) {{
      '{cfg_keys_joined}' -split ',' | Where-Object {{ $_ -like "$wordToComplete*" }} | ForEach-Object {{
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
      }}
      return
    }}
  }}
  if ($wordToComplete -like '-*') {{
    $flags | Where-Object {{ $_.n -like "$wordToComplete*" -and ($_.c.Count -eq 0 -or $_.c -contains $cmd) }} | ForEach-Object {{
      [System.Management.Automation.CompletionResult]::new($_.n, $_.n, 'ParameterName', $_.d)
    }}
    return
  }}
  if (-not $cmd) {{
    $cmds | Where-Object {{ $_.n -like "$wordToComplete*" }} | ForEach-Object {{
      [System.Management.Automation.CompletionResult]::new($_.n, $_.n, 'ParameterValue', $_.d)
    }}
  }}
}}
"#
    )
}

pub fn completion_script(shell: Option<&str>) -> Result<String, String> {
    let raw = shell.unwrap_or("");
    match raw.to_ascii_lowercase().as_str() {
        "bash" => Ok(bash()),
        "zsh" => Ok(zsh()),
        "fish" => Ok(fish()),
        "powershell" | "pwsh" => Ok(powershell()),
        _ => {
            let quoted = match shell {
                Some(s) => serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\"")),
                None => "undefined".to_string(),
            };
            Err(if is_es() {
                format!(
                    "Shell no reconocido: {quoted}. Vale uno de: {}.",
                    SHELLS.join(", ")
                )
            } else {
                format!(
                    "Unrecognized shell: {quoted}. Expected one of: {}.",
                    SHELLS.join(", ")
                )
            })
        }
    }
}
