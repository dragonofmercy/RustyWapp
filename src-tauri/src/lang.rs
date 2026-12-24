//! Texts of the app, from `locales`. To add a language: its file, a line in `LANGUAGES`, and an option in `ui/settings.html`.

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// Code, primary language id of Windows, texts. The first one is for the Windows languages we do not have.
const LANGUAGES: [(&str, u16, &str); 2] = [("en", 0x09, include_str!("../locales/en.json")), ("fr", 0x0c, include_str!("../locales/fr.json"))];

static TEXTS: LazyLock<Vec<HashMap<String, String>>> = LazyLock::new(|| LANGUAGES.iter().map(|(code, _, json)| serde_json::from_str(json).unwrap_or_else(|e| panic!("{code}.json: {e}"))).collect());
static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn exists(code: &str) -> bool {
    LANGUAGES.iter().any(|language| language.0 == code)
}

/// `None` follows Windows.
pub fn select(code: Option<&str>) {
    let index = match code {
        Some(code) => LANGUAGES.iter().position(|language| language.0 == code),
        None => from_windows(unsafe { GetUserDefaultUILanguage() }),
    };
    CURRENT.store(index.unwrap_or(0), Ordering::Relaxed);
}

/// The low 10 bits are the language, the others the country.
fn from_windows(id: u16) -> Option<usize> {
    LANGUAGES.iter().position(|language| language.1 == id & 0x3ff)
}

pub fn t(key: &str) -> &str {
    TEXTS[CURRENT.load(Ordering::Relaxed)].get(key).map_or(key, String::as_str)
}

/// With `value` in place of `{}`.
pub fn t_with(key: &str, value: impl ToString) -> String {
    t(key).replace("{}", &value.to_string())
}

/// Script that translates a page which includes `i18n.js`.
pub fn script() -> String {
    let current = CURRENT.load(Ordering::Relaxed);
    format!("window.translate?.(\"{}\", {});", LANGUAGES[current].0, serde_json::json!(TEXTS[current]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_is_translated() {
        let placeholders = |text: &str| text.matches("{}").count();
        for texts in &TEXTS[1..] {
            assert_eq!(texts.len(), TEXTS[0].len());
            for (key, english) in &TEXTS[0] {
                assert_eq!(texts.get(key).map(|text| placeholders(text)), Some(placeholders(english)), "{key}");
            }
        }
        for page in [include_str!("../ui/titlebar.html"), include_str!("../ui/settings.html")] {
            for attribute in ["data-t=\"", "data-label=\"", "data-title=\""] {
                for rest in page.split(attribute).skip(1) {
                    let key = rest.split('"').next().unwrap();
                    assert!(TEXTS[0].contains_key(key), "{key}");
                }
            }
        }
    }

    #[test]
    fn windows_language() {
        // Switzerland, Canada, then German.
        assert_eq!(from_windows(0x100c), Some(1));
        assert_eq!(from_windows(0x0c0c), Some(1));
        assert_eq!(from_windows(0x0409), Some(0));
        assert_eq!(from_windows(0x0407), None);
    }
}
