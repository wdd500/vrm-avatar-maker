//! Language state for the native shell.
//!
//! The locale is one of two values, is persisted as a tiny JSON file, and every
//! string shown by GPUI comes from `Strings`. Keeping the dictionaries here makes
//! a missing translation a compile-time-visible omission rather than a stray
//! English word in the Chinese UI.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    Zh,
}

impl Locale {
    pub fn toggle(self) -> Self {
        match self {
            Locale::En => Locale::Zh,
            Locale::Zh => Locale::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Zh => "zh",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Locale::En => "EN",
            Locale::Zh => "中文",
        }
    }
}

/// Every string the GPUI shell can show. One struct, two constructors: there is
/// no path that falls back to a hard-coded English literal.
pub struct Strings {
    pub app_title: &'static str,
    pub app_subtitle: &'static str,
    pub language: &'static str,
    pub section_header: &'static str,
    pub sections: [&'static str; 10],
    pub actions: &'static str,
    pub download_vrm: &'static str,
    pub open_vrm: &'static str,
    pub download_glb: &'static str,
    pub surprise: &'static str,
    pub copy_link: &'static str,
    pub from_photo: &'static str,
    pub status_ready: &'static str,
    pub status_loading: &'static str,
    pub status_offline: &'static str,
    pub footer_local: &'static str,
    pub footer_hint: &'static str,
}

pub fn strings(locale: Locale) -> Strings {
    match locale {
        Locale::En => Strings {
            app_title: "VRM AVATAR STUDIO",
            app_subtitle: "Make a realistic VRM 1.0 avatar",
            language: "Language",
            section_header: "BUILD YOUR AVATAR",
            sections: [
                "Start",
                "Body",
                "Skin and eyes",
                "Hair",
                "Face shape",
                "Beard, glasses, eyebrows",
                "Hat",
                "Makeup",
                "Clothes",
                "Expressions",
            ],
            actions: "OUTPUT",
            download_vrm: "Download VRM",
            open_vrm: "Open VRM",
            download_glb: "GLB",
            surprise: "Surprise me",
            copy_link: "Copy link",
            from_photo: "From a photo",
            status_ready: "Preview ready",
            status_loading: "Loading local editor…",
            status_offline: "Local assets only",
            footer_local: "Runs entirely on this computer",
            footer_hint: "Nothing is uploaded",
        },
        Locale::Zh => Strings {
            app_title: "VRM 化身工坊",
            app_subtitle: "制作写实风格的 VRM 1.0 虚拟形象",
            language: "语言",
            section_header: "打造你的化身",
            sections: [
                "起始形象",
                "身体",
                "皮肤与眼睛",
                "发型",
                "脸型",
                "胡须、眼镜、眉毛",
                "帽子",
                "妆容",
                "服装",
                "表情",
            ],
            actions: "导出",
            download_vrm: "下载 VRM",
            open_vrm: "打开 VRM",
            download_glb: "下载 GLB",
            surprise: "随机生成",
            copy_link: "复制链接",
            from_photo: "从照片生成",
            status_ready: "预览已就绪",
            status_loading: "正在加载本地编辑器…",
            status_offline: "仅使用本地资源",
            footer_local: "所有操作均在本机完成",
            footer_hint: "不会上传任何数据",
        },
    }
}

/// Pure parsing so the persisted value can be checked without touching disk.
pub fn parse_locale(json: &str) -> Locale {
    if json.contains("\"zh\"") {
        Locale::Zh
    } else {
        Locale::En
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
    let path = settings_path();
    match fs::read_to_string(path) {
        Ok(text) => parse_locale(&text),
        Err(_) => Locale::En,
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

pub fn ensure_output_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_locales_and_defaults() {
        assert_eq!(parse_locale("{\"locale\":\"zh\"}\n"), Locale::Zh);
        assert_eq!(parse_locale("{\"locale\":\"en\"}\n"), Locale::En);
        assert_eq!(parse_locale("{}"), Locale::En);
    }

    #[test]
    fn round_trips_through_json() {
        assert_eq!(parse_locale(locale_json(Locale::Zh)), Locale::Zh);
        assert_eq!(parse_locale(locale_json(Locale::En)), Locale::En);
    }

    #[test]
    fn toggle_is_an_involution() {
        assert_eq!(Locale::En.toggle(), Locale::Zh);
        assert_eq!(Locale::Zh.toggle().toggle(), Locale::Zh);
    }

    #[test]
    fn both_dictionaries_have_ten_sections() {
        assert_eq!(strings(Locale::En).sections.len(), 10);
        assert_eq!(strings(Locale::Zh).sections.len(), 10);
    }
}
