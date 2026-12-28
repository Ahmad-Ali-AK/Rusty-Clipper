//! Global hotkey binding & Cinnamon `gsettings` auto-register/repair.

use std::path::Path;
use std::process::Command;

const BASE_SCHEMA: &str = "org.cinnamon.desktop.keybindings";
const SLOT_ID: &str = "rusty-clipper";
const SLOT_SCHEMA: &str =
    "org.cinnamon.desktop.keybindings.custom-keybinding:/org/cinnamon/desktop/keybindings/custom-keybindings/rusty-clipper/";

fn gsettings_get(schema: &str, key: &str) -> Option<String> {
    let out = Command::new("gsettings").args(["get", schema, key]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn parse_gsettings_list(raw: &str) -> Vec<String> {
    let s = raw.strip_prefix("@as ").unwrap_or(raw).trim();
    if !s.starts_with('[') || !s.ends_with(']') {
        return Vec::new();
    }
    s[1..s.len() - 1]
        .split(',')
        .map(|item| item.trim().trim_matches('\'').trim_matches('"').to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

pub fn register_cinnamon_keybinding(binding: &str, command: &str, name: &str) -> bool {
    let Some(raw) = gsettings_get(BASE_SCHEMA, "custom-list") else {
        return false;
    };
    let mut items = parse_gsettings_list(&raw);
    if !items.iter().any(|x| x == SLOT_ID) {
        items.push(SLOT_ID.to_string());
        let formatted = format!(
            "[{}]",
            items.iter().map(|i| format!("'{i}'")).collect::<Vec<_>>().join(", ")
        );
        let ok = Command::new("gsettings")
            .args(["set", BASE_SCHEMA, "custom-list", &formatted])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return false;
        }
    }
    let _ = Command::new("gsettings").args(["set", SLOT_SCHEMA, "name", name]).status();
    let _ = Command::new("gsettings").args(["set", SLOT_SCHEMA, "command", command]).status();
    Command::new("gsettings")
        .args(["set", SLOT_SCHEMA, "binding", &format!("['{binding}']")])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn ensure_cinnamon_keybinding(binding: &str, exec_path: &str, name: &str) {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    if !desktop.contains("cinnamon") {
        return;
    }
    let desired_cmd = format!("{exec_path} --toggle");
    let raw_list = gsettings_get(BASE_SCHEMA, "custom-list").unwrap_or_default();
    let registered = parse_gsettings_list(&raw_list).iter().any(|x| x == SLOT_ID);
    let current_cmd = if registered {
        gsettings_get(SLOT_SCHEMA, "command").map(|s| s.trim_matches('\'').trim_matches('"').to_string())
    } else {
        None
    };
    let current_bin = current_cmd
        .as_deref()
        .and_then(|c| c.split_whitespace().next())
        .unwrap_or("");
    let needs_update = !registered
        || current_bin.is_empty()
        || !Path::new(current_bin).exists()
        || (exec_path == "/usr/bin/rusty-clipper" && current_cmd.as_deref() != Some(desired_cmd.as_str()));
    if needs_update {
        let _ = register_cinnamon_keybinding(binding, &desired_cmd, name);
    }
}
