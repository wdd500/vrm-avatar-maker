//! Language state for the native shell.
//!
//! The editor page owns the language setting (web/editor/i18n.js): it shows
//! EN/中文 inside its own frame and persists the choice in the WebView's
//! localStorage. This file keeps the shell's side: the tiny settings.json
//! (used as the seed for a fresh WebView storage and to redraw the native
//! title bar after a restart) and the output folder for downloads.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    Zh,
}

impl Locale {
    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Zh => "zh",
        }
    }
}

/// The few strings the native window itself shows (title bar). The page
/// carries every editor label; keeping these complete means a new native
/// label gets both languages at once.
pub struct Strings {
    pub app_title: &'static str,
}

pub fn strings(locale: Locale) -> Strings {
    match locale {
        Locale::En => Strings {
            app_title: "VRM Avatar Maker",
        },
        Locale::Zh => Strings {
            app_title: "VRM 化身工坊",
        },
    }
}

/// Pure parsing so the persisted value can be checked without touching disk.
pub fn parse_locale(json: &str) -> Locale {
    if json.contains("\"en\"") {
        Locale::En
    } else {
        Locale::Zh // no file yet: match the page's default
    }
}

pub fn locale_json(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "{\"locale\":\"en\"}\n",
        Locale::Zh => "{\"locale\":\"zh\"}\n",
    }
}

fn settings_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("VRM_SETTINGS_DIR") {
        return PathBuf::from(dir);
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("VrmAvatarStudio");
    }
    PathBuf::from(".")
}

pub fn settings_path() -> PathBuf {
    settings_dir().join("settings.json")
}

pub fn load_locale() -> Locale {
    match fs::read_to_string(settings_path()) {
        Ok(text) => parse_locale(&text),
        Err(_) => Locale::Zh,
    }
}

pub fn save_locale(locale: Locale) -> std::io::Result<()> {
    let dir = settings_dir();
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("settings.json"), locale_json(locale))
}

/// Output folder for downloaded avatars, overridable for the proof run.
pub fn output_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("VRM_OUTPUT_DIR") {
        return PathBuf::from(dir);
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home).join("Documents").join("VRM Avatars");
    }
    PathBuf::from(".")
}

/// Recently chosen download folders, most recent first. Kept beside
/// settings.json so the next download dialog opens on the last folder used.
fn recent_folders_file() -> PathBuf {
    settings_dir().join("recent-folders.txt")
}

pub const RECENT_LIMIT: usize = 5;

/// Pure parsing/ordering so the memory can be checked without touching disk.
pub fn parse_recent_folders(text: &str) -> Vec<PathBuf> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(PathBuf::from)
        .collect()
}

pub fn push_recent_folder(list: &mut Vec<PathBuf>, dir: &Path) {
    let dir = dir.to_path_buf();
    list.retain(|p| p != &dir);
    list.insert(0, dir);
    list.truncate(RECENT_LIMIT);
}

pub fn load_recent_folders() -> Vec<PathBuf> {
    parse_recent_folders(&fs::read_to_string(recent_folders_file()).unwrap_or_default())
}

pub fn load_download_dir() -> PathBuf {
    load_recent_folders()
        .into_iter()
        .next()
        .unwrap_or_else(output_dir)
}

pub fn remember_folder(dir: &Path) -> std::io::Result<()> {
    let mut list = load_recent_folders();
    push_recent_folder(&mut list, dir);
    let text = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    fs::create_dir_all(settings_dir())?;
    fs::write(recent_folders_file(), text.as_bytes())
}

/// Where the WebView keeps its own storage (cookies, cache). The language is
/// NOT remembered here: the shell's port changes on every launch, so it puts
/// the saved locale in the page address instead.
pub fn webview_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("VRM_WEBVIEW_DATA_DIR") {
        return PathBuf::from(dir);
    }
    settings_dir().join("webview")
}

pub fn ensure_output_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_locales_and_defaults_to_zh() {
        assert_eq!(parse_locale("{\"locale\":\"zh\"}\n"), Locale::Zh);
        assert_eq!(parse_locale("{\"locale\":\"en\"}\n"), Locale::En);
        assert_eq!(parse_locale("{}"), Locale::Zh); // matches the page's default
    }

    #[test]
    fn round_trips_through_json() {
        assert_eq!(parse_locale(locale_json(Locale::Zh)), Locale::Zh);
        assert_eq!(parse_locale(locale_json(Locale::En)), Locale::En);
    }

    #[test]
    fn recent_folders_are_parsed_from_lines() {
        assert_eq!(
            parse_recent_folders(" D:/avatars \n\nC:/Users/me/Downloads\n"),
            vec![PathBuf::from("D:/avatars"), PathBuf::from("C:/Users/me/Downloads")]
        );
        assert!(parse_recent_folders(" \n").is_empty());
        assert_eq!(
            parse_recent_folders("\u{feff}D:/avatars\n"),
            vec![PathBuf::from("D:/avatars")]
        );
    }

    #[test]
    fn remembering_a_folder_moves_it_to_the_front_without_duplicates() {
        let mut list = vec![PathBuf::from("C:/one"), PathBuf::from("C:/two")];
        push_recent_folder(&mut list, Path::new("C:/two"));
        assert_eq!(list, vec![PathBuf::from("C:/two"), PathBuf::from("C:/one")]);
        for name in ["a", "b", "c", "d", "e", "f"] {
            push_recent_folder(&mut list, Path::new(&format!("C:/{name}")));
        }
        assert_eq!(list.len(), RECENT_LIMIT);
        assert_eq!(list[0], PathBuf::from("C:/f"));
    }

    #[test]
    fn codes_match_the_page_storage_values() {
        assert_eq!(Locale::En.code(), "en");
        assert_eq!(Locale::Zh.code(), "zh");
    }

    #[test]
    fn both_locales_have_a_window_title() {
        assert!(!strings(Locale::En).app_title.is_empty());
        assert!(!strings(Locale::Zh).app_title.is_empty());
    }

    #[test]
    fn webview_storage_lives_next_to_the_settings() {
        assert!(webview_data_dir().ends_with("webview"));
        assert!(webview_data_dir().starts_with(settings_dir()));
    }
}
