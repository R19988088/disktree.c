//! Interface language: English, or Simplified Chinese.
//!
//! The app's own text is written in English at its call sites and read
//! through [`t`] (a fixed string) or [`tf`] (a template with `{}`
//! placeholders). English returns the text as written; Chinese looks it up
//! in the table generated into `i18n_zh.rs`. Text with no entry falls back
//! to English, so a missing translation never blanks the interface.
//!
//! The choice is remembered in `language` beside the SSH host list, in the
//! user's config directory. Until one is saved, the system language decides.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

#[path = "i18n_zh.rs"]
mod i18n_zh;

/// A language the interface can be shown in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    /// English, the language the text is written in.
    #[default]
    En,
    /// Simplified Chinese.
    Zh,
}

impl Lang {
    /// Every language, in the order the picker lists them.
    pub const ALL: [Self; 2] = [Self::En, Self::Zh];

    /// The language's own name, never translated.
    pub const fn native(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Zh => "\u{7b80}\u{4f53}\u{4e2d}\u{6587}",
        }
    }

    /// Short label on the top bar's switch button.
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Zh => "\u{4e2d}\u{6587}",
        }
    }

    /// The value stored in the `language` file.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Zh => "zh",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        match tag.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Some(Self::En),
            "zh" | "zh-cn" | "zh-hans" | "zh-sg" => Some(Self::Zh),
            _ => None,
        }
    }

    const fn from_u8(value: u8) -> Self {
        if value == 1 { Self::Zh } else { Self::En }
    }

    const fn as_u8(self) -> u8 {
        match self {
            Self::En => 0,
            Self::Zh => 1,
        }
    }
}

/// The language in force; 0 English, 1 Chinese.
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The language the interface is shown in now.
pub fn lang() -> Lang {
    Lang::from_u8(CURRENT.load(Ordering::Relaxed))
}

/// Make `lang` the interface language, without saving the choice.
fn set_lang(lang: Lang) {
    CURRENT.store(lang.as_u8(), Ordering::Relaxed);
}

/// The directory the app keeps its preferences in: the parent of the SSH
/// host list, so both follow the same per-user rules on every platform.
fn config_dir() -> Option<PathBuf> {
    crate::state::config_dir()
}

/// Where the language choice is saved.
pub fn language_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("language"))
}

/// Pick the language for this run: the saved choice if there is one, else
/// the system language, else English.
pub fn init() {
    let saved = language_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|tag| Lang::from_tag(&tag));
    set_lang(saved.or_else(system_language).unwrap_or(Lang::En));
}

/// Switch the interface language and remember the choice for next time.
pub fn apply(lang: Lang) {
    set_lang(lang);
    if let Some(path) = language_path() {
        save_to(&path, lang);
    }
}

fn save_to(path: &std::path::Path, lang: Lang) {
    if let Some(parent) = path.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return;
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, format!("{}\n", lang.tag())).is_ok() {
        let _ = std::fs::rename(tmp, path);
    }
}

/// The user's system language, when it is one the app speaks.
///
/// The operating system's UI locale comes from `sys-locale` (user default
/// on Windows, `AppleLanguages` on macOS, the locale variables on Unix);
/// the POSIX variables are checked as a fallback for terminals that set
/// them. The app itself contains no `unsafe`, so the platform call lives
/// in that crate.
fn system_language() -> Option<Lang> {
    let tag = sys_locale::get_locale().or_else(|| {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|name| std::env::var(name).ok())
            .filter(|value| !value.is_empty())
    })?;
    // "zh-CN", "zh_CN.UTF-8", "zh-Hans" all start with the language code.
    let tag = tag.replace('_', "-").to_ascii_lowercase();
    if tag == "zh" || tag.starts_with("zh-") {
        Some(Lang::Zh)
    } else if tag == "en" || tag.starts_with("en-") {
        Some(Lang::En)
    } else {
        None
    }
}

/// [`tf`] for a template written at the call site: `tf!("{:.1} s", secs)`.
///
/// Used for templates whose placeholders are all positional `{}`, which
/// `format!` would otherwise have taken, and for which the arguments can be
/// passed straight through. Templates that also name local variables are
/// rewritten to a plain [`tf`] call instead.
#[macro_export]
macro_rules! tf {
    ($en:literal $(, $arg:expr)* $(,)?) => {
        $crate::i18n::tf($en, &[$(&($arg)),*])
    };
}

/// `en` in the language shown now.
pub fn t(en: &'static str) -> &'static str {
    if lang() == Lang::En {
        return en;
    }
    i18n_zh::zh(en).unwrap_or(en)
}

/// `en` in the language shown now, with its placeholders filled from
/// `args`.
///
/// A placeholder is `{}` or `{name}`, optionally with `:.0` / `:.1`
/// precision. Placeholders that carry no digits are filled left to right
/// from `args`, so the English template and its translation each take the
/// same arguments. A numbered placeholder such as `{0}` reads `args[0]`
/// directly and leaves the left-to-right count alone: a translation uses
/// it to drop an argument English needs (a plural `s`) or to reorder.
pub fn tf(en: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    fill(t(en), args)
}

fn fill(template: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut next = 0usize;
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                if chars.peek() == Some(&'{') {
                    let _ = chars.next();
                    out.push('{');
                    continue;
                }
                let mut token = String::new();
                for inner in chars.by_ref() {
                    if inner == '}' {
                        break;
                    }
                    token.push(inner);
                }
                let (name, spec) = token
                    .split_once(':')
                    .map_or((token.as_str(), ""), |(n, s)| (n, s));
                let slot = if let Ok(index) = name.parse::<usize>() {
                    Some(index)
                } else {
                    let current = next;
                    next += 1;
                    Some(current)
                };
                if let Some(value) =
                    slot.and_then(|index| args.get(index)).copied()
                {
                    out.push_str(&render(value, spec));
                }
            }
            '}' if chars.peek() == Some(&'}') => {
                let _ = chars.next();
                out.push('}');
            }
            other => out.push(other),
        }
    }
    out
}

fn render(value: &dyn std::fmt::Display, spec: &str) -> String {
    match spec {
        ".0" => format!("{value:.0}"),
        ".1" => format!("{value:.1}"),
        _ => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chinese_looks_up_and_english_is_unchanged() {
        // Read the table directly: the language in force is process-wide,
        // and other tests draw English while this one runs.
        assert_eq!(i18n_zh::zh("Size"), Some("\u{5927}\u{5c0f}"));
        assert_eq!(i18n_zh::zh("no such text"), None);
        assert_eq!(fill("{} used", &[&"1 GB"]), "1 GB used");
    }

    #[test]
    fn placeholders_fill_in_order_and_by_number() {
        assert_eq!(fill("{} / {} = {}", &[&1, &2, &3]), "1 / 2 = 3");
        assert_eq!(fill("{} then {}", &[&"a", &"b"]), "a then b");
        // Numbered slots read by index and leave the running count alone.
        assert_eq!(fill("{0} {} {2}", &[&"a", &"b", &"c"]), "a a c");
        assert_eq!(fill("{0} of {2}", &[&"a", &"b", &"c"]), "a of c");
        assert_eq!(fill("{{}} {}", &[&7]), "{} 7");
        assert_eq!(fill("{:.1}%", &[&12.34]), "12.3%");
        assert_eq!(fill("{value:.0}%", &[&12.6]), "13%");
    }

    #[test]
    fn tags_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_tag(lang.tag()), Some(lang));
            assert_eq!(Lang::from_u8(lang.as_u8()), lang);
        }
        assert_eq!(Lang::from_tag("zh-CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_tag("fr"), None);
    }

    #[test]
    fn saved_language_reads_back() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config").join("language");
        save_to(&path, Lang::Zh);
        let saved = std::fs::read_to_string(&path).expect("saved");
        assert_eq!(Lang::from_tag(&saved), Some(Lang::Zh));
        save_to(&path, Lang::En);
        let saved = std::fs::read_to_string(&path).expect("saved");
        assert_eq!(Lang::from_tag(&saved), Some(Lang::En));
    }
}
