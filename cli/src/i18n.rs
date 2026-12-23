// Internationalization (i18n) for the drop CLI.
// Default language is English (`Lang::En`); Spanish (`Lang::Es`) can be selected
// via `--lang es`, `DROP_LANG=es`, or `drop config set lang es`.

use std::env;
use std::sync::atomic::{AtomicU8, Ordering};

pub use crate::shared::codes::Lang;

pub const DEFAULT_LANG: Lang = Lang::En;

const LANG_EN: u8 = 0;
const LANG_ES: u8 = 1;

static ACTIVE_LANG: AtomicU8 = AtomicU8::new(LANG_EN);

#[inline]
pub fn current_lang() -> Lang {
    match ACTIVE_LANG.load(Ordering::Relaxed) {
        LANG_ES => Lang::Es,
        _ => Lang::En,
    }
}

#[inline]
pub fn set_lang(lang: Lang) {
    let val = match lang {
        Lang::En => LANG_EN,
        Lang::Es => LANG_ES,
    };
    ACTIVE_LANG.store(val, Ordering::Relaxed);
}

#[inline]
pub fn is_es() -> bool {
    current_lang() == Lang::Es
}

#[inline]
pub fn t<'a>(en: &'a str, es: &'a str) -> &'a str {
    if is_es() { es } else { en }
}

pub fn lang_code(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en",
        Lang::Es => "es",
    }
}

pub fn parse_lang(raw: &str) -> Result<Lang, String> {
    let norm = raw.trim().to_ascii_lowercase();
    match norm.as_str() {
        "en" | "eng" | "english" | "ingles" | "inglés" => Ok(Lang::En),
        "es" | "esp" | "spanish" | "espanol" | "español" | "castellano" => Ok(Lang::Es),
        _ if norm.starts_with("en-") || norm.starts_with("en_") => Ok(Lang::En),
        _ if norm.starts_with("es-") || norm.starts_with("es_") => Ok(Lang::Es),
        _ => Err(if is_es() {
            format!("Idioma no válido: \"{raw}\". Valores válidos: en, es.")
        } else {
            format!("Invalid language: \"{raw}\". Valid values: en, es.")
        }),
    }
}

pub fn env_lang() -> Option<Result<Lang, String>> {
    let val = env::var("DROP_LANG").ok()?;
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(parse_lang(trimmed))
}
