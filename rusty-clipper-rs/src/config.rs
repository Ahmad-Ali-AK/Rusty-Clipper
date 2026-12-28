//! Lightweight JSON configuration compatible with `~/.config/rusty-clipper/config.json`.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Config {
    pub path: PathBuf,
    pub hotkey: String,
    pub max_items: usize,
    pub max_text_bytes: usize,
    pub ttl_minutes: u64,
    pub auto_paste: bool,
    pub terminal_shift_paste: bool,
    pub theme: String,
    pub open_at_cursor: bool,
    pub ignore_whitespace_only: bool,
    pub pinned_on_top: bool,
    pub paused: bool,
    pub show_tray: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            path: default_config_path(),
            hotkey: "<Super>v".to_string(),
            max_items: 50,
            max_text_bytes: 1_048_576,
            ttl_minutes: 0,
            auto_paste: true,
            terminal_shift_paste: true,
            theme: "dark".to_string(),
            open_at_cursor: true,
            ignore_whitespace_only: true,
            pinned_on_top: true,
            paused: false,
            show_tray: true,
        }
    }
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn default_config_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
        .join("rusty-clipper")
        .join("config.json")
}

pub fn default_data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local").join("share"))
        .join("rusty-clipper")
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn extract_raw_value<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let rest = &json[pos + needle.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    if val.starts_with('"') {
        let mut escaped = false;
        for (idx, c) in val[1..].char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
            } else if c == '"' {
                return Some(&val[..idx + 2]);
            }
        }
        None
    } else {
        let end = val
            .find(|c: char| matches!(c, ',' | '}' | '\n' | '\r'))
            .unwrap_or(val.len());
        Some(val[..end].trim())
    }
}

fn parse_json_str(raw: &str) -> Option<String> {
    if raw.len() < 2 || !raw.starts_with('"') || !raw.ends_with('"') {
        return None;
    }
    let mut out = String::with_capacity(raw.len() - 2);
    let mut chars = raw[1..raw.len() - 1].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => break,
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

impl Config {
    pub fn load_from(path: &Path) -> Self {
        let mut cfg = Self {
            path: path.to_path_buf(),
            ..Self::default()
        };
        let Ok(content) = fs::read_to_string(path) else {
            return cfg;
        };
        if let Some(v) = extract_raw_value(&content, "hotkey").and_then(parse_json_str) {
            if !v.is_empty() {
                cfg.hotkey = v;
            }
        }
        if let Some(v) = extract_raw_value(&content, "theme").and_then(parse_json_str) {
            if matches!(v.as_str(), "dark" | "light") {
                cfg.theme = v;
            }
        }
        if let Some(v) = extract_raw_value(&content, "max_items").and_then(|s| s.parse().ok()) {
            cfg.max_items = v;
        }
        if let Some(v) = extract_raw_value(&content, "max_text_bytes").and_then(|s| s.parse().ok()) {
            cfg.max_text_bytes = v;
        }
        if let Some(v) = extract_raw_value(&content, "ttl_minutes").and_then(|s| s.parse().ok()) {
            cfg.ttl_minutes = v;
        }
        if let Some(v) = extract_raw_value(&content, "auto_paste").and_then(|s| s.parse().ok()) {
            cfg.auto_paste = v;
        }
        if let Some(v) = extract_raw_value(&content, "terminal_shift_paste").and_then(|s| s.parse().ok()) {
            cfg.terminal_shift_paste = v;
        }
        if let Some(v) = extract_raw_value(&content, "open_at_cursor").and_then(|s| s.parse().ok()) {
            cfg.open_at_cursor = v;
        }
        if let Some(v) = extract_raw_value(&content, "ignore_whitespace_only").and_then(|s| s.parse().ok()) {
            cfg.ignore_whitespace_only = v;
        }
        if let Some(v) = extract_raw_value(&content, "pinned_on_top").and_then(|s| s.parse().ok()) {
            cfg.pinned_on_top = v;
        }
        if let Some(v) = extract_raw_value(&content, "paused").and_then(|s| s.parse().ok()) {
            cfg.paused = v;
        }
        if let Some(v) = extract_raw_value(&content, "show_tray").and_then(|s| s.parse().ok()) {
            cfg.show_tray = v;
        }
        cfg
    }

    pub fn load() -> Self {
        Self::load_from(&default_config_path())
    }

    pub fn save(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let body = format!(
            "{{\n  \"hotkey\": \"{}\",\n  \"max_items\": {},\n  \"max_text_bytes\": {},\n  \"ttl_minutes\": {},\n  \"auto_paste\": {},\n  \"terminal_shift_paste\": {},\n  \"theme\": \"{}\",\n  \"open_at_cursor\": {},\n  \"ignore_whitespace_only\": {},\n  \"pinned_on_top\": {},\n  \"paused\": {},\n  \"show_tray\": {}\n}}\n",
            json_escape(&self.hotkey),
            self.max_items,
            self.max_text_bytes,
            self.ttl_minutes,
            self.auto_paste,
            self.terminal_shift_paste,
            json_escape(&self.theme),
            self.open_at_cursor,
            self.ignore_whitespace_only,
            self.pinned_on_top,
            self.paused,
            self.show_tray,
        );
        let tmp = self.path.with_extension("tmp");
        if fs::write(&tmp, body).is_ok() {
            let _ = fs::rename(&tmp, &self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_config() {
        let dir = std::env::temp_dir().join(format!("rusty_clipper_cfg_test_{}", std::process::id()));
        let path = dir.join("config.json");
        let mut cfg = Config::load_from(&path);
        cfg.hotkey = "<Super>v".into();
        cfg.max_items = 80;
        cfg.ttl_minutes = 30;
        cfg.theme = "light".into();
        cfg.paused = true;
        cfg.save();

        let reloaded = Config::load_from(&path);
        assert_eq!(reloaded.hotkey, "<Super>v");
        assert_eq!(reloaded.max_items, 80);
        assert_eq!(reloaded.ttl_minutes, 30);
        assert_eq!(reloaded.theme, "light");
        assert!(reloaded.paused);
        let _ = fs::remove_dir_all(&dir);
    }
}
