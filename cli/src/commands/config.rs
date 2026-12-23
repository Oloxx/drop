// Subcommand `drop config`: interactive menu, setup wizard, and preference management.

use std::io::{self, BufRead, IsTerminal, Write};

use crate::config::{
    CONFIG_KEY_NAMES, CONFIG_KEYS, Config, Section, SetOutcome, ValueKind, ValueOrigin,
    config_file_path, delete_config_at, effective_lang, format_bool, key_spec, load_config_from,
    normalize_key, parse_bool_str, save_config_to,
};
use crate::i18n::{is_es, set_lang, t};
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, RESET, YELLOW};

pub const CONFIG_SUBCOMMANDS: &[&str] = &["init", "show", "get", "set", "unset", "reset", "path"];

fn print_config_usage() {
    if is_es() {
        eprintln!(
            "\n  {BOLD}Uso de drop config:{RESET}
    drop config                     Abre el menú interactivo (o muestra la configuración sin TTY)
    drop config init                Ejecuta el asistente guiado de configuración inicial
    drop config show                Muestra la configuración activa y el origen de cada valor
    drop config get <clave>         Imprime el valor guardado para una clave
    drop config set <clave> <valor> Valida y guarda una preferencia
    drop config unset <clave>       Restablece una clave al valor por defecto
    drop config reset [-y]          Elimina el archivo de configuración
    drop config path                Imprime la ruta del archivo de configuración

  {DIM}Claves disponibles:{RESET} {}
",
            CONFIG_KEY_NAMES.join(", ")
        );
    } else {
        eprintln!(
            "\n  {BOLD}drop config usage:{RESET}
    drop config                     Open interactive menu (or show config without a TTY)
    drop config init                Run the guided initial setup wizard
    drop config show                Show active configuration and where each value comes from
    drop config get <key>           Print the saved value for a key
    drop config set <key> <value>   Validate and save a preference
    drop config unset <key>         Reset a key back to its default value
    drop config reset [-y]          Delete the configuration file
    drop config path                Print the configuration file path

  {DIM}Available keys:{RESET} {}
",
            CONFIG_KEY_NAMES.join(", ")
        );
    }
}

pub fn run_config(args: &[String]) -> i32 {
    if args.is_empty() {
        let force_prompt = std::env::var("DROP_FORCE_PROMPT").ok().as_deref() == Some("1");
        if (io::stdin().is_terminal() && io::stdout().is_terminal()) || force_prompt {
            return run_menu();
        }
        return run_show();
    }

    match args[0].as_str() {
        "init" | "wizard" => {
            if args.len() > 1 {
                if is_es() {
                    eprintln!(
                        "\n  {RED}Argumento inesperado en `drop config init`: {}{RESET}",
                        args[1]
                    );
                } else {
                    eprintln!(
                        "\n  {RED}Unexpected argument for `drop config init`: {}{RESET}",
                        args[1]
                    );
                }
                print_config_usage();
                return 1;
            }
            run_wizard()
        }
        "show" | "list" => {
            if args.len() > 1 {
                if is_es() {
                    eprintln!(
                        "\n  {RED}Argumento inesperado en `drop config show`: {}{RESET}",
                        args[1]
                    );
                } else {
                    eprintln!(
                        "\n  {RED}Unexpected argument for `drop config show`: {}{RESET}",
                        args[1]
                    );
                }
                print_config_usage();
                return 1;
            }
            run_show()
        }
        "path" => {
            if args.len() > 1 {
                if is_es() {
                    eprintln!(
                        "\n  {RED}Argumento inesperado en `drop config path`: {}{RESET}",
                        args[1]
                    );
                } else {
                    eprintln!(
                        "\n  {RED}Unexpected argument for `drop config path`: {}{RESET}",
                        args[1]
                    );
                }
                print_config_usage();
                return 1;
            }
            println!("{}", config_file_path().display());
            0
        }
        "get" => {
            if args.len() != 2 {
                eprintln!(
                    "\n  {RED}{}{RESET}",
                    t("Usage: drop config get <key>", "Uso: drop config get <clave>")
                );
                print_config_usage();
                return 1;
            }
            run_get(&args[1])
        }
        "set" => {
            if args.len() < 3 {
                eprintln!(
                    "\n  {RED}{}{RESET}",
                    t(
                        "Usage: drop config set <key> <value>",
                        "Uso: drop config set <clave> <valor>",
                    )
                );
                print_config_usage();
                return 1;
            }
            let val = args[2..].join(" ");
            run_set(&args[1], &val)
        }
        "unset" | "rm" | "del" => {
            if args.len() != 2 {
                eprintln!(
                    "\n  {RED}{}{RESET}",
                    t(
                        "Usage: drop config unset <key>",
                        "Uso: drop config unset <clave>",
                    )
                );
                print_config_usage();
                return 1;
            }
            run_unset(&args[1])
        }
        "reset" => {
            let mut auto_yes = false;
            for arg in &args[1..] {
                match arg.as_str() {
                    "-y" | "--yes" => auto_yes = true,
                    other => {
                        if is_es() {
                            eprintln!(
                                "\n  {RED}Opción desconocida en `drop config reset`: {other}{RESET}"
                            );
                        } else {
                            eprintln!(
                                "\n  {RED}Unknown option for `drop config reset`: {other}{RESET}"
                            );
                        }
                        print_config_usage();
                        return 1;
                    }
                }
            }
            run_reset(auto_yes)
        }
        other => {
            if is_es() {
                eprintln!("\n  {RED}Subcomando desconocido en `drop config`: {other}{RESET}");
            } else {
                eprintln!("\n  {RED}Unknown subcommand for `drop config`: {other}{RESET}");
            }
            print_config_usage();
            1
        }
    }
}

fn load_for_edit() -> Result<(std::path::PathBuf, Config), i32> {
    let path = config_file_path();
    match load_config_from(&path) {
        Ok(Some(cfg)) => Ok((path, cfg)),
        Ok(None) => Ok((path, Config::default())),
        Err(err) => {
            eprintln!("\n  {RED}✖ {err}{RESET}");
            eprintln!(
                "  {DIM}{}{RESET}\n",
                t(
                    "You can reset the file with `drop config reset -y`.",
                    "Puedes restablecer el archivo con `drop config reset -y`.",
                )
            );
            Err(1)
        }
    }
}

pub fn run_show() -> i32 {
    let path = config_file_path();
    let (cfg, file_status) = match load_config_from(&path) {
        Ok(Some(c)) => (c, format!("{GREEN}{}{RESET}", t("active", "activo"))),
        Ok(None) => (
            Config::default(),
            format!(
                "{DIM}{}{RESET}",
                t(
                    "not created yet (using defaults)",
                    "aún no creado (usando valores por defecto)",
                )
            ),
        ),
        Err(err) => {
            eprintln!(
                "\n  {YELLOW}{}: {err}{RESET}",
                t("Warning", "Aviso")
            );
            (
                Config::default(),
                format!(
                    "{RED}{}{RESET}",
                    t(
                        "invalid (run `drop config reset`)",
                        "inválido (usa `drop config reset`)",
                    )
                ),
            )
        }
    };

    println!(
        "\n{BOLD}================================================================{RESET}"
    );
    println!(
        "  {CYAN}drop config{RESET} — {BOLD}{}{RESET}",
        t("Active configuration", "Configuración activa")
    );
    println!(
        "{BOLD}================================================================{RESET}"
    );
    println!(
        "  {DIM}{}:{RESET} {} ({file_status})",
        t("File", "Archivo"),
        path.display()
    );

    let sections = [
        Section::Network,
        Section::Send,
        Section::Recv,
        Section::Advanced,
    ];

    for sec in sections {
        println!("\n  {BOLD}{}{RESET}", sec.title());
        for spec in CONFIG_KEYS.iter().filter(|k| k.section == sec) {
            let (val, origin) = cfg.effective_display(spec.key);
            let val_fmt = match origin {
                ValueOrigin::Config => format!("{GREEN}{val}{RESET}"),
                ValueOrigin::Env => format!("{YELLOW}{val}{RESET}"),
                ValueOrigin::Default => format!("{DIM}{val}{RESET}"),
            };
            let origin_fmt = match origin {
                ValueOrigin::Config => format!("{CYAN}(config){RESET}"),
                ValueOrigin::Env => format!("{YELLOW}(env){RESET}"),
                ValueOrigin::Default => format!("{DIM}({}){RESET}", origin.label()),
            };
            println!(
                "    {CYAN}{:<12}{RESET} {:<36} {} {}",
                spec.key,
                spec.label(),
                val_fmt,
                origin_fmt
            );
        }
    }

    println!(
        "\n  {DIM}{}{RESET}\n",
        t(
            "Edit interactively with `drop config` or set a key with `drop config set <key> <value>`.",
            "Edita interactivamente con `drop config` o cambia una clave con `drop config set <clave> <valor>`.",
        )
    );
    0
}

fn run_get(key: &str) -> i32 {
    let Some(canonical) = normalize_key(key) else {
        eprintln!("\n  {RED}✖ {}{RESET}\n", crate::config::unknown_key_error(key));
        return 1;
    };
    let Ok((_path, cfg)) = load_for_edit() else {
        return 1;
    };
    match cfg.get_raw(canonical) {
        Ok(Some(v)) => {
            println!("{v}");
            0
        }
        Ok(None) => {
            let (eff, origin) = cfg.effective_display(canonical);
            if is_es() {
                eprintln!(
                    "  {DIM}La clave \"{canonical}\" no está fijada en config.json (valor actual: {eff}, origen: {}).{RESET}",
                    origin.label()
                );
            } else {
                eprintln!(
                    "  {DIM}Key \"{canonical}\" is not set in config.json (current value: {eff}, source: {}).{RESET}",
                    origin.label()
                );
            }
            1
        }
        Err(err) => {
            eprintln!("\n  {RED}✖ {err}{RESET}\n");
            1
        }
    }
}

fn run_set(key: &str, value: &str) -> i32 {
    let Some(canonical) = normalize_key(key) else {
        eprintln!("\n  {RED}✖ {}{RESET}\n", crate::config::unknown_key_error(key));
        return 1;
    };
    let Ok((path, mut cfg)) = load_for_edit() else {
        return 1;
    };
    match cfg.set_value(canonical, value) {
        Ok(SetOutcome::Set(v)) => {
            if let Err(err) = save_config_to(&path, &cfg) {
                eprintln!("\n  {RED}✖ {err}{RESET}\n");
                return 1;
            }
            if canonical == "lang" {
                set_lang(effective_lang(&cfg).0);
            }
            println!(
                "\n  {GREEN}✔ {BOLD}{canonical}{RESET}{GREEN} = {v}{RESET} {DIM}({}){RESET}\n",
                path.display()
            );
            0
        }
        Ok(SetOutcome::Cleared) => {
            if let Err(err) = save_config_to(&path, &cfg) {
                eprintln!("\n  {RED}✖ {err}{RESET}\n");
                return 1;
            }
            if canonical == "lang" {
                set_lang(effective_lang(&cfg).0);
            }
            if is_es() {
                println!(
                    "\n  {GREEN}✔ {BOLD}{canonical}{RESET}{GREEN} restablecido al valor por defecto{RESET} {DIM}({}){RESET}\n",
                    path.display()
                );
            } else {
                println!(
                    "\n  {GREEN}✔ {BOLD}{canonical}{RESET}{GREEN} reset to default{RESET} {DIM}({}){RESET}\n",
                    path.display()
                );
            }
            0
        }
        Err(err) => {
            eprintln!("\n  {RED}✖ {err}{RESET}\n");
            1
        }
    }
}

fn run_unset(key: &str) -> i32 {
    let Some(canonical) = normalize_key(key) else {
        eprintln!("\n  {RED}✖ {}{RESET}\n", crate::config::unknown_key_error(key));
        return 1;
    };
    let Ok((path, mut cfg)) = load_for_edit() else {
        return 1;
    };
    match cfg.unset_value(canonical) {
        Ok(existed) => {
            if (path.exists() || existed)
                && let Err(err) = save_config_to(&path, &cfg)
            {
                eprintln!("\n  {RED}✖ {err}{RESET}\n");
                return 1;
            }
            if canonical == "lang" {
                set_lang(effective_lang(&cfg).0);
            }
            if existed {
                if is_es() {
                    println!(
                        "\n  {GREEN}✔ {BOLD}{canonical}{RESET}{GREEN} restablecido al valor por defecto.{RESET}\n"
                    );
                } else {
                    println!(
                        "\n  {GREEN}✔ {BOLD}{canonical}{RESET}{GREEN} reset to default.{RESET}\n"
                    );
                }
            } else if is_es() {
                println!(
                    "\n  {DIM}La clave \"{canonical}\" ya usaba el valor por defecto.{RESET}\n"
                );
            } else {
                println!("\n  {DIM}Key \"{canonical}\" was already using its default value.{RESET}\n");
            }
            0
        }
        Err(err) => {
            eprintln!("\n  {RED}✖ {err}{RESET}\n");
            1
        }
    }
}

fn run_reset(auto_yes: bool) -> i32 {
    let path = config_file_path();
    if !path.exists() {
        if is_es() {
            println!(
                "\n  {DIM}No hay archivo de configuración en {} (ya se usan los valores por defecto).{RESET}\n",
                path.display()
            );
        } else {
            println!(
                "\n  {DIM}No configuration file at {} (already using defaults).{RESET}\n",
                path.display()
            );
        }
        return 0;
    }

    let force_prompt = std::env::var("DROP_FORCE_PROMPT").ok().as_deref() == Some("1");
    if !auto_yes && (io::stdin().is_terminal() || force_prompt) {
        let mut stdin = io::stdin().lock();
        let prompt = if is_es() {
            format!(
                "\n  ¿Eliminar la configuración guardada en {}? (s/N): ",
                path.display()
            )
        } else {
            format!(
                "\n  Delete saved configuration at {}? (y/N): ",
                path.display()
            )
        };
        match read_prompt_line(&mut stdin, &prompt) {
            Some(ans) if is_yes(&ans) => {}
            _ => {
                println!(
                    "  {DIM}{}{RESET}\n",
                    t("Operation cancelled.", "Operación cancelada.")
                );
                return 0;
            }
        }
    }

    match delete_config_at(&path) {
        Ok(true) => {
            if is_es() {
                println!(
                    "\n  {GREEN}✔ Configuración restablecida (eliminado {}).{RESET}\n",
                    path.display()
                );
            } else {
                println!(
                    "\n  {GREEN}✔ Configuration reset (removed {}).{RESET}\n",
                    path.display()
                );
            }
            0
        }
        Ok(false) => {
            println!(
                "\n  {DIM}{}{RESET}\n",
                t("Already using default values.", "Ya se usaban los valores por defecto.")
            );
            0
        }
        Err(err) => {
            eprintln!("\n  {RED}✖ {err}{RESET}\n");
            1
        }
    }
}

fn read_prompt_line<R: BufRead>(reader: &mut R, prompt: &str) -> Option<String> {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(0) => None,
        Ok(_) => Some(line.trim().to_string()),
        Err(_) => None,
    }
}

fn is_yes(ans: &str) -> bool {
    matches!(
        ans.trim().to_ascii_lowercase().as_str(),
        "s" | "si" | "sí" | "y" | "yes"
    )
}

fn render_menu(cfg: &Config, path: &std::path::Path, dirty: bool) {
    println!(
        "\n{BOLD}================================================================{RESET}"
    );
    let dirty_badge = if dirty {
        format!(
            " {YELLOW}* {}{RESET}",
            t("unsaved changes", "cambios sin guardar")
        )
    } else {
        String::new()
    };
    println!(
        "  {CYAN}drop config{RESET} — {BOLD}{}{RESET}{dirty_badge}",
        t("Default preferences menu", "Menú de preferencias por defecto")
    );
    println!(
        "{BOLD}================================================================{RESET}"
    );
    println!("  {DIM}{}:{RESET} {}", t("File", "Archivo"), path.display());

    let sections = [
        Section::Network,
        Section::Send,
        Section::Recv,
        Section::Advanced,
    ];

    let mut idx = 1usize;
    for sec in sections {
        println!("\n  {BOLD}{}{RESET}", sec.title());
        for spec in CONFIG_KEYS.iter().filter(|k| k.section == sec) {
            let (val, origin) = cfg.effective_display(spec.key);
            let val_fmt = match origin {
                ValueOrigin::Config => format!("{GREEN}[{val}]{RESET}"),
                ValueOrigin::Env => format!("{YELLOW}[{val} · env]{RESET}"),
                ValueOrigin::Default => format!("{DIM}[{val}]{RESET}"),
            };
            println!(
                "    {CYAN}[{:>2}]{RESET} {:<12} {:<36} {val_fmt}",
                idx,
                spec.key,
                spec.label()
            );
            idx += 1;
        }
    }

    if is_es() {
        println!("\n  {BOLD}Acciones{RESET}");
        println!("    {CYAN}[ a]{RESET} Asistente guiado paso a paso");
        println!("    {CYAN}[ r]{RESET} Restablecer todo a valores por defecto");
        println!("    {GREEN}[ g]{RESET} Guardar y salir");
        println!("    {DIM}[ q]{RESET} Salir sin guardar");
    } else {
        println!("\n  {BOLD}Actions{RESET}");
        println!("    {CYAN}[ i]{RESET} Guided setup wizard");
        println!("    {CYAN}[ r]{RESET} Reset all to defaults");
        println!("    {GREEN}[ s]{RESET} Save and exit");
        println!("    {DIM}[ q]{RESET} Quit without saving");
    }
}

fn prompt_edit_text_key<R: BufRead>(reader: &mut R, cfg: &mut Config, key: &str) -> bool {
    let Some(spec) = key_spec(key) else {
        return false;
    };
    let (current, _) = cfg.effective_display(spec.key);
    println!("\n  {BOLD}{}{RESET} — {}", spec.key, spec.label());
    println!("  {DIM}{}{RESET}", spec.hint());
    if is_es() {
        println!(
            "  {DIM}Valor actual: [{current}] · Pulsa Enter para mantener o '-' para volver al defecto.{RESET}"
        );
    } else {
        println!(
            "  {DIM}Current value: [{current}] · Press Enter to keep or '-' to reset to default.{RESET}"
        );
    }
    loop {
        let Some(input) = read_prompt_line(reader, t("  New value: ", "  Nuevo valor: ")) else {
            return false;
        };
        if input.is_empty() {
            println!("  {DIM}{}{RESET}", t("No changes.", "Sin cambios."));
            return false;
        }
        match cfg.set_value(spec.key, &input) {
            Ok(SetOutcome::Set(v)) => {
                if spec.key == "lang" {
                    set_lang(effective_lang(cfg).0);
                }
                println!("  {GREEN}✔ {} = {v}{RESET}", spec.key);
                return true;
            }
            Ok(SetOutcome::Cleared) => {
                if spec.key == "lang" {
                    set_lang(effective_lang(cfg).0);
                }
                if is_es() {
                    println!(
                        "  {GREEN}✔ {} restablecido al valor por defecto{RESET}",
                        spec.key
                    );
                } else {
                    println!("  {GREEN}✔ {} reset to default{RESET}", spec.key);
                }
                return true;
            }
            Err(err) => {
                println!("  {RED}✖ {err}{RESET}");
            }
        }
    }
}

/// Main interactive menu (`drop config`).
pub fn run_menu() -> i32 {
    let path = config_file_path();
    let mut cfg = match load_config_from(&path) {
        Ok(Some(c)) => c,
        Ok(None) => Config::default(),
        Err(err) => {
            eprintln!("\n  {YELLOW}{}: {err}{RESET}", t("Warning", "Aviso"));
            eprintln!(
                "  {DIM}{}{RESET}",
                t(
                    "Starting from defaults (saving will repair the file).",
                    "Se empezará desde valores por defecto (al guardar se corregirá el archivo).",
                )
            );
            Config::default()
        }
    };

    let mut dirty = false;
    let mut stdin = io::stdin().lock();

    loop {
        render_menu(&cfg, &path, dirty);
        let prompt = if is_es() {
            format!(
                "\n  Elige una opción (1-{}, a, r, g, q): ",
                CONFIG_KEYS.len()
            )
        } else {
            format!(
                "\n  Choose an option (1-{}, i, r, s, q): ",
                CONFIG_KEYS.len()
            )
        };
        let Some(choice) = read_prompt_line(&mut stdin, &prompt) else {
            println!();
            return 0;
        };
        let lower = choice.trim().to_ascii_lowercase();
        match lower.as_str() {
            "s" | "save" | "g" | "guardar" | "w" => {
                if let Err(err) = save_config_to(&path, &cfg) {
                    eprintln!("\n  {RED}✖ {err}{RESET}\n");
                    return 1;
                }
                if is_es() {
                    println!(
                        "\n  {GREEN}✔ Configuración guardada en {}.{RESET}\n",
                        path.display()
                    );
                } else {
                    println!(
                        "\n  {GREEN}✔ Configuration saved to {}.{RESET}\n",
                        path.display()
                    );
                }
                return 0;
            }
            "q" | "quit" | "salir" | "exit" => {
                if dirty {
                    println!(
                        "  {DIM}{}{RESET}\n",
                        t("Changes discarded.", "Cambios descartados.")
                    );
                } else {
                    println!();
                }
                return 0;
            }
            "r" | "reset" => {
                cfg = Config::default();
                set_lang(effective_lang(&cfg).0);
                dirty = true;
                println!(
                    "  {YELLOW}{}{RESET}",
                    t(
                        "All options reset to defaults (press 's' to save).",
                        "Todas las opciones restablecidas a defecto (pulsa 'g' para guardar).",
                    )
                );
            }
            "i" | "init" | "wizard" | "a" | "asistente" => {
                drop(stdin);
                return run_wizard_on(&mut cfg, &path);
            }
            _ => {
                if let Ok(num) = lower.parse::<usize>()
                    && (1..=CONFIG_KEYS.len()).contains(&num)
                {
                    let spec = CONFIG_KEYS[num - 1];
                    match spec.kind {
                        ValueKind::Bool => match cfg.toggle_bool(spec.key) {
                            Ok(val) => {
                                dirty = true;
                                println!(
                                    "  {GREEN}✔ {} = {}{RESET}",
                                    spec.key,
                                    format_bool(val)
                                );
                            }
                            Err(err) => println!("  {RED}✖ {err}{RESET}"),
                        },
                        ValueKind::Text => {
                            if prompt_edit_text_key(&mut stdin, &mut cfg, spec.key) {
                                dirty = true;
                            }
                        }
                    }
                } else if is_es() {
                    println!(
                        "  {RED}Opción no reconocida: \"{choice}\". Usa un número del 1 al {}, 'a', 'r', 'g' o 'q'.{RESET}",
                        CONFIG_KEYS.len()
                    );
                } else {
                    println!(
                        "  {RED}Unrecognized option: \"{choice}\". Enter a number 1-{}, 'i', 'r', 's', or 'q'.{RESET}",
                        CONFIG_KEYS.len()
                    );
                }
            }
        }
    }
}

/// Guided setup wizard (`drop config init` and offered after `drop install`).
pub fn run_wizard() -> i32 {
    let path = config_file_path();
    let mut cfg = match load_config_from(&path) {
        Ok(Some(c)) => c,
        Ok(None) => Config::default(),
        Err(err) => {
            eprintln!("\n  {YELLOW}{}: {err}{RESET}", t("Warning", "Aviso"));
            Config::default()
        }
    };
    run_wizard_on(&mut cfg, &path)
}

fn wizard_ask_text<R: BufRead>(
    reader: &mut R,
    cfg: &mut Config,
    step: &str,
    key: &str,
    question: &str,
) -> Option<()> {
    let spec = key_spec(key)?;
    let (current, _) = cfg.effective_display(spec.key);
    println!("\n  {CYAN}[{step}]{RESET} {BOLD}{question}{RESET}");
    if is_es() {
        println!("  {DIM}{} · '-' vuelve al valor por defecto{RESET}", spec.hint());
    } else {
        println!("  {DIM}{} · '-' resets to default{RESET}", spec.hint());
    }
    loop {
        let prompt = format!("  [{current}]: ");
        let input = read_prompt_line(reader, &prompt)?;
        if input.is_empty() {
            return Some(());
        }
        match cfg.set_value(spec.key, &input) {
            Ok(_) => {
                if spec.key == "lang" {
                    set_lang(effective_lang(cfg).0);
                }
                return Some(());
            }
            Err(err) => println!("  {RED}✖ {err}{RESET}"),
        }
    }
}

fn wizard_ask_bool<R: BufRead>(
    reader: &mut R,
    cfg: &mut Config,
    step: &str,
    key: &str,
    question: &str,
    default_val: bool,
) -> Option<()> {
    let current = match key {
        "relay" => cfg.relay.unwrap_or(default_val),
        "yes" => cfg.yes.unwrap_or(default_val),
        "once" => cfg.once.unwrap_or(default_val),
        "no_qr" => cfg.no_qr.unwrap_or(default_val),
        "overwrite" => cfg.overwrite.unwrap_or(default_val),
        "no_resume" => cfg.no_resume.unwrap_or(default_val),
        "direct_only" => cfg.direct_only.unwrap_or(default_val),
        "auto_update" => cfg.auto_update.unwrap_or(default_val),
        _ => default_val,
    };
    let hint = if is_es() {
        if current { "S/n" } else { "s/N" }
    } else if current {
        "Y/n"
    } else {
        "y/N"
    };
    println!("\n  {CYAN}[{step}]{RESET} {BOLD}{question}{RESET}");
    loop {
        let prompt = format!("  ({hint}): ");
        let input = read_prompt_line(reader, &prompt)?;
        if input.is_empty() {
            return Some(());
        }
        match parse_bool_str(&input) {
            Ok(v) => {
                if v == default_val {
                    let _ = cfg.unset_value(key);
                } else {
                    let _ = cfg.set_value(key, if v { "true" } else { "false" });
                }
                return Some(());
            }
            Err(err) => println!("  {RED}✖ {err}{RESET}"),
        }
    }
}

fn run_wizard_on(cfg: &mut Config, path: &std::path::Path) -> i32 {
    println!(
        "\n{BOLD}================================================================{RESET}"
    );
    println!(
        "  {CYAN}drop config init{RESET} — {BOLD}{}{RESET}",
        t("Initial setup wizard", "Asistente de configuración inicial")
    );
    println!(
        "{BOLD}================================================================{RESET}"
    );
    println!(
        "  {DIM}{}{RESET}",
        t(
            "Press Enter at any step to keep the value shown in brackets.",
            "Pulsa Enter en cualquier paso para mantener el valor entre corchetes.",
        )
    );
    println!(
        "  {DIM}{}{RESET}",
        t(
            "You can always override any preference per command with CLI flags.",
            "Siempre podrás anular cualquier preferencia puntualmente con flags en el comando.",
        )
    );

    let mut stdin = io::stdin().lock();

    let steps_ok = (|| -> Option<()> {
        wizard_ask_text(
            &mut stdin,
            cfg,
            "1/11",
            "lang",
            t("Default CLI language (en / es)", "Idioma por defecto del CLI (en / es)"),
        )?;
        wizard_ask_text(
            &mut stdin,
            cfg,
            "2/11",
            "server",
            t("Default signaling server", "Servidor de señalización por defecto"),
        )?;
        wizard_ask_text(
            &mut stdin,
            cfg,
            "3/11",
            "out",
            t(
                "Default destination folder when receiving (drop recv)",
                "Carpeta de destino por defecto al recibir (drop recv)",
            ),
        )?;
        wizard_ask_bool(
            &mut stdin,
            cfg,
            "4/11",
            "overwrite",
            t(
                "Overwrite existing files at destination (--overwrite)?",
                "¿Sobrescribir archivos existentes en destino (--overwrite)?",
            ),
            false,
        )?;
        wizard_ask_bool(
            &mut stdin,
            cfg,
            "5/11",
            "no_resume",
            t(
                "Disable resuming .part downloads (--no-resume)?",
                "¿Desactivar la reanudación de descargas .part (--no-resume)?",
            ),
            false,
        )?;
        wizard_ask_bool(
            &mut stdin,
            cfg,
            "6/11",
            "yes",
            t(
                "Accept connections without confirmation prompts (-y / --yes)?",
                "¿Aceptar conexiones sin pedir confirmación (-y / --yes)?",
            ),
            false,
        )?;
        wizard_ask_bool(
            &mut stdin,
            cfg,
            "7/11",
            "once",
            t(
                "Automatically close channel after the first download (--once)?",
                "¿Cerrar el canal automáticamente tras la primera descarga (--once)?",
            ),
            false,
        )?;
        wizard_ask_text(
            &mut stdin,
            cfg,
            "8/11",
            "expire",
            t(
                "Auto-expire duration when sending (--expire, e.g. 10m or 2h)",
                "Caducidad automática al enviar (--expire, ej. 10m o 2h)",
            ),
        )?;
        wizard_ask_bool(
            &mut stdin,
            cfg,
            "9/11",
            "no_qr",
            t(
                "Hide QR code when sending (--no-qr)?",
                "¿Ocultar el código QR al enviar (--no-qr)?",
            ),
            false,
        )?;
        wizard_ask_text(
            &mut stdin,
            cfg,
            "10/11",
            "limit",
            t(
                "Default bandwidth limit (--limit, e.g. 10M)",
                "Límite de ancho de banda por defecto (--limit, ej. 10M)",
            ),
        )?;
        wizard_ask_bool(
            &mut stdin,
            cfg,
            "11/11",
            "relay",
            t(
                "Always force transfer via relay server (--relay)?",
                "¿Forzar siempre transferencia por servidor relay (--relay)?",
            ),
            false,
        )?;

        println!();
        let adv = read_prompt_line(
            &mut stdin,
            t(
                "  Configure advanced options (port, speed, serve, auto-update)? (y/N): ",
                "  ¿Configurar opciones avanzadas (puerto, speed, serve, auto-update)? (s/N): ",
            ),
        )?;
        if is_yes(&adv) {
            wizard_ask_text(
                &mut stdin,
                cfg,
                "adv 1/6",
                "port",
                t(
                    "Fixed local TCP port for send/speed (-p)",
                    "Puerto TCP local fijo para send/speed (-p)",
                ),
            )?;
            wizard_ask_text(
                &mut stdin,
                cfg,
                "adv 2/6",
                "speed_time",
                t(
                    "Seconds per phase in drop speed (-t)",
                    "Segundos por fase en drop speed (-t)",
                ),
            )?;
            wizard_ask_bool(
                &mut stdin,
                cfg,
                "adv 3/6",
                "direct_only",
                t(
                    "Force direct TCP only in drop speed (--direct-only)?",
                    "¿Forzar solo TCP directo en drop speed (--direct-only)?",
                ),
                false,
            )?;
            wizard_ask_text(
                &mut stdin,
                cfg,
                "adv 4/6",
                "serve_host",
                t(
                    "Default listen address for drop serve (-H)",
                    "Dirección de escucha por defecto para drop serve (-H)",
                ),
            )?;
            wizard_ask_text(
                &mut stdin,
                cfg,
                "adv 5/6",
                "serve_port",
                t(
                    "Default listen port for drop serve (-p)",
                    "Puerto de escucha por defecto para drop serve (-p)",
                ),
            )?;
            wizard_ask_bool(
                &mut stdin,
                cfg,
                "adv 6/6",
                "auto_update",
                t(
                    "Automatically check for updates in the background?",
                    "¿Comprobar actualizaciones en segundo plano automáticamente?",
                ),
                true,
            )?;
        }

        Some(())
    })();

    if steps_ok.is_none() {
        println!(
            "\n  {DIM}{}{RESET}\n",
            t("Wizard cancelled.", "Asistente cancelado.")
        );
        return 0;
    }

    println!(
        "\n  {BOLD}{}{RESET}",
        t(
            "Summary of custom preferences:",
            "Resumen de preferencias personalizadas:",
        )
    );
    let mut custom_count = 0usize;
    for spec in CONFIG_KEYS {
        if let Ok(Some(v)) = cfg.get_raw(spec.key) {
            println!("    {CYAN}{:<12}{RESET} = {GREEN}{v}{RESET}", spec.key);
            custom_count += 1;
        }
    }
    if custom_count == 0 {
        println!(
            "    {DIM}{}{RESET}",
            t(
                "(All options set to their default values)",
                "(Todas las opciones en su valor por defecto)",
            )
        );
    }

    let confirm_prompt = if is_es() {
        format!("\n  ¿Guardar configuración en {}? (S/n): ", path.display())
    } else {
        format!("\n  Save configuration to {}? (Y/n): ", path.display())
    };
    match read_prompt_line(&mut stdin, &confirm_prompt) {
        Some(ans) if !ans.is_empty() && !is_yes(&ans) => {
            println!(
                "  {DIM}{}{RESET}\n",
                t("No changes saved.", "No se han guardado cambios.")
            );
            0
        }
        None => {
            println!(
                "  {DIM}{}{RESET}\n",
                t("No changes saved.", "No se han guardado cambios.")
            );
            0
        }
        _ => match save_config_to(path, cfg) {
            Ok(()) => {
                if is_es() {
                    println!(
                        "\n  {GREEN}✔ Configuración guardada en {}.",
                        path.display()
                    );
                    println!(
                        "  {DIM}Puedes revisarla o editarla en cualquier momento con `drop config`.{RESET}\n"
                    );
                } else {
                    println!("\n  {GREEN}✔ Configuration saved to {}.", path.display());
                    println!(
                        "  {DIM}You can review or edit it anytime with `drop config`.{RESET}\n"
                    );
                }
                0
            }
            Err(err) => {
                eprintln!("\n  {RED}✖ {err}{RESET}\n");
                1
            }
        },
    }
}
