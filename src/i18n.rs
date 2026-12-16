//! Bilingual Localization Engine (English & Persian / فارسی)
//! Select language via `--lang en|fa` or `AG_BYPASS_LANG=fa`.

use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Fa,
}

static ACTIVE_LANG: OnceLock<Lang> = OnceLock::new();

pub fn init_from_env_and_args(args: &[String]) -> Lang {
    let mut selected = match std::env::var("AG_BYPASS_LANG")
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "fa" | "persian" | "farsi" => Lang::Fa,
        "en" | "english" => Lang::En,
        _ => Lang::Fa,
    };

    for pair in args.windows(2) {
        if pair[0] == "--lang" || pair[0] == "-l" {
            selected = match pair[1].to_lowercase().as_str() {
                "fa" | "persian" => Lang::Fa,
                _ => Lang::En,
            };
        }
    }

    *ACTIVE_LANG.get_or_init(|| selected)
}

#[allow(dead_code)]
pub fn current() -> Lang {
    *ACTIVE_LANG.get_or_init(|| Lang::Fa)
}

#[allow(dead_code)]
pub fn t(en: &'static str, fa: &'static str) -> &'static str {
    match current() {
        Lang::En => en,
        Lang::Fa => fa,
    }
}
