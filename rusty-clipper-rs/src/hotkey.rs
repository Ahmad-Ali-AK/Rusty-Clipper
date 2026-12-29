//! Global hotkey binding & cross-desktop native shortcut registration
//! (Cinnamon, GNOME/Ubuntu/Pop!_OS/Budgie/Unity, MATE, XFCE, KDE Plasma).

use std::path::Path;
use std::process::Command;

const CINNAMON_BASE: &str = "org.cinnamon.desktop.keybindings";
const CINNAMON_SLOT_ID: &str = "rusty-clipper";
const CINNAMON_SLOT_SCHEMA: &str =
    "org.cinnamon.desktop.keybindings.custom-keybinding:/org/cinnamon/desktop/keybindings/custom-keybindings/rusty-clipper/";

const GNOME_BASE: &str = "org.gnome.settings-daemon.plugins.media-keys";
const GNOME_SLOT_PATH: &str =
    "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/rusty-clipper/";
const GNOME_SLOT_SCHEMA: &str =
    "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding:/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/rusty-clipper/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopEnv {
    Cinnamon,
    Gnome,
    Mate,
    Xfce,
    Kde,
    Other,
}

impl DesktopEnv {
    pub fn detect() -> Self {
        let xdg = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
        let sess = std::env::var("DESKTOP_SESSION").unwrap_or_default().to_lowercase();
        let combined = format!("{xdg}:{sess}");
        if combined.contains("cinnamon") {
            Self::Cinnamon
        } else if combined.contains("gnome")
            || combined.contains("ubuntu")
            || combined.contains("pop")
            || combined.contains("budgie")
            || combined.contains("unity")
        {
            Self::Gnome
        } else if combined.contains("mate") {
            Self::Mate
        } else if combined.contains("xfce") {
            Self::Xfce
        } else if combined.contains("kde") || combined.contains("plasma") {
            Self::Kde
        } else {
            Self::Other
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Cinnamon => "Cinnamon",
            Self::Gnome => "GNOME / Ubuntu",
            Self::Mate => "MATE",
            Self::Xfce => "XFCE",
            Self::Kde => "KDE Plasma",
            Self::Other => "X11 Keybinder",
        }
    }
}

fn command_exists(bin: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {bin} >/dev/null 2>&1")])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn gsettings_get(schema: &str, key: &str) -> Option<String> {
    let out = Command::new("gsettings").args(["get", schema, key]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn gsettings_set(schema: &str, key: &str, val: &str) -> bool {
    Command::new("gsettings")
        .args(["set", schema, key, val])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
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

fn format_gsettings_list(items: &[String]) -> String {
    if items.is_empty() {
        "@as []".to_string()
    } else {
        format!(
            "[{}]",
            items.iter().map(|i| format!("'{i}'")).collect::<Vec<_>>().join(", ")
        )
    }
}

fn register_cinnamon_keybinding(binding: &str, command: &str, name: &str) -> bool {
    let Some(raw) = gsettings_get(CINNAMON_BASE, "custom-list") else {
        return false;
    };
    let mut items = parse_gsettings_list(&raw);
    if !items.iter().any(|x| x == CINNAMON_SLOT_ID) {
        items.push(CINNAMON_SLOT_ID.to_string());
        if !gsettings_set(CINNAMON_BASE, "custom-list", &format_gsettings_list(&items)) {
            return false;
        }
    }
    let _ = gsettings_set(CINNAMON_SLOT_SCHEMA, "name", name);
    let _ = gsettings_set(CINNAMON_SLOT_SCHEMA, "command", command);
    gsettings_set(CINNAMON_SLOT_SCHEMA, "binding", &format!("['{binding}']"))
}

fn register_gnome_keybinding(binding: &str, command: &str, name: &str) -> bool {
    let Some(raw) = gsettings_get(GNOME_BASE, "custom-keybindings") else {
        return false;
    };
    let mut items = parse_gsettings_list(&raw);
    if !items.iter().any(|x| x == GNOME_SLOT_PATH) {
        items.push(GNOME_SLOT_PATH.to_string());
        if !gsettings_set(GNOME_BASE, "custom-keybindings", &format_gsettings_list(&items)) {
            return false;
        }
    }
    // GNOME Shell binds <Super>v to toggle-message-tray by default; free it if needed.
    if binding.eq_ignore_ascii_case("<super>v") {
        if let Some(tray_raw) = gsettings_get("org.gnome.shell.keybindings", "toggle-message-tray") {
            let tray_keys = parse_gsettings_list(&tray_raw);
            if tray_keys.iter().any(|k| k.eq_ignore_ascii_case("<super>v")) {
                let filtered: Vec<String> = tray_keys
                    .into_iter()
                    .filter(|k| !k.eq_ignore_ascii_case("<super>v"))
                    .collect();
                let _ = gsettings_set(
                    "org.gnome.shell.keybindings",
                    "toggle-message-tray",
                    &format_gsettings_list(&filtered),
                );
            }
        }
    }
    let _ = gsettings_set(GNOME_SLOT_SCHEMA, "name", name);
    let _ = gsettings_set(GNOME_SLOT_SCHEMA, "command", command);
    gsettings_set(GNOME_SLOT_SCHEMA, "binding", binding)
}

fn register_mate_keybinding(binding: &str, command: &str) -> bool {
    let cmd_schema = "org.mate.Marco.keybinding-commands";
    let key_schema = "org.mate.Marco.global-keybindings";
    let mut chosen_idx: Option<usize> = None;

    for i in 1..=12 {
        let key = format!("command-{i}");
        if let Some(val) = gsettings_get(cmd_schema, &key) {
            let clean = val.trim_matches('\'').trim_matches('"');
            if clean.contains("rusty-clipper") {
                chosen_idx = Some(i);
                break;
            }
            if chosen_idx.is_none() && (clean.is_empty() || clean == "disabled") {
                chosen_idx = Some(i);
            }
        }
    }
    let Some(idx) = chosen_idx else {
        return false;
    };
    let ok_cmd = gsettings_set(cmd_schema, &format!("command-{idx}"), command);
    let ok_key = gsettings_set(key_schema, &format!("run-command-{idx}"), binding);
    ok_cmd && ok_key
}

fn register_xfce_keybinding(binding: &str, command: &str) -> bool {
    if !command_exists("xfconf-query") {
        return false;
    }
    // Remove stale rusty-clipper bindings in /commands/custom if any.
    if let Ok(out) = Command::new("xfconf-query")
        .args(["-c", "xfce4-keyboard-shortcuts", "-p", "/commands/custom", "-l", "-v"])
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                if line.contains("rusty-clipper") {
                    if let Some(prop) = line.split_whitespace().next() {
                        let target_prop = format!("/commands/custom/{binding}");
                        if prop != target_prop {
                            let _ = Command::new("xfconf-query")
                                .args(["-c", "xfce4-keyboard-shortcuts", "-p", prop, "-r"])
                                .status();
                        }
                    }
                }
            }
        }
    }
    let prop = format!("/commands/custom/{binding}");
    Command::new("xfconf-query")
        .args(["-c", "xfce4-keyboard-shortcuts", "-p", &prop, "-n", "-t", "string", "-s", command])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn gtk_accel_to_kde(binding: &str) -> String {
    let mut rest = binding.trim();
    let mut mods = Vec::new();
    while let Some(start) = rest.find('<') {
        let Some(end) = rest[start..].find('>') else {
            break;
        };
        let token = &rest[start + 1..start + end].to_lowercase();
        match token.as_str() {
            "super" | "mod4" | "meta" => mods.push("Meta"),
            "control" | "ctrl" | "primary" => mods.push("Ctrl"),
            "alt" | "mod1" => mods.push("Alt"),
            "shift" => mods.push("Shift"),
            _ => {}
        }
        rest = &rest[start + end + 1..];
    }
    let key = if rest.len() == 1 {
        rest.to_uppercase()
    } else {
        rest.to_string()
    };
    if mods.is_empty() {
        key
    } else {
        format!("{}+{}", mods.join("+"), key)
    }
}

fn register_kde_keybinding(binding: &str, name: &str) -> bool {
    let kwrite = if command_exists("kwriteconfig6") {
        "kwriteconfig6"
    } else if command_exists("kwriteconfig5") {
        "kwriteconfig5"
    } else {
        return false;
    };
    let kde_key = gtk_accel_to_kde(binding);
    let val = format!("{kde_key},none,{name}");
    let ok = Command::new(kwrite)
        .args([
            "--file",
            "kglobalshortcutsrc",
            "--group",
            "rusty-clipper.desktop",
            "--key",
            "_launch",
            &val,
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if ok {
        for qdbus in ["qdbus6", "qdbus", "qdbus-qt5"] {
            if command_exists(qdbus) {
                let _ = Command::new(qdbus)
                    .args(["org.kde.kglobalaccel", "/kglobalaccel", "org.kde.KGlobalAccel.reloadConfig"])
                    .status();
                break;
            }
        }
    }
    ok
}

pub fn register_desktop_keybinding(binding: &str, command: &str, name: &str) -> (bool, &'static str) {
    let de = DesktopEnv::detect();
    let ok = match de {
        DesktopEnv::Cinnamon => register_cinnamon_keybinding(binding, command, name),
        DesktopEnv::Gnome => register_gnome_keybinding(binding, command, name),
        DesktopEnv::Mate => register_mate_keybinding(binding, command),
        DesktopEnv::Xfce => register_xfce_keybinding(binding, command),
        DesktopEnv::Kde => register_kde_keybinding(binding, name),
        DesktopEnv::Other => false,
    };
    (ok, de.display_name())
}

pub fn ensure_desktop_keybinding(binding: &str, exec_path: &str, name: &str) {
    let de = DesktopEnv::detect();
    let desired_cmd = format!("{exec_path} --toggle");
    match de {
        DesktopEnv::Cinnamon => {
            let raw_list = gsettings_get(CINNAMON_BASE, "custom-list").unwrap_or_default();
            let registered = parse_gsettings_list(&raw_list).iter().any(|x| x == CINNAMON_SLOT_ID);
            let current_cmd = if registered {
                gsettings_get(CINNAMON_SLOT_SCHEMA, "command")
                    .map(|s| s.trim_matches('\'').trim_matches('"').to_string())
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
        DesktopEnv::Gnome => {
            let raw_list = gsettings_get(GNOME_BASE, "custom-keybindings").unwrap_or_default();
            let registered = parse_gsettings_list(&raw_list).iter().any(|x| x == GNOME_SLOT_PATH);
            let current_cmd = if registered {
                gsettings_get(GNOME_SLOT_SCHEMA, "command")
                    .map(|s| s.trim_matches('\'').trim_matches('"').to_string())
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
                let _ = register_gnome_keybinding(binding, &desired_cmd, name);
            }
        }
        DesktopEnv::Xfce | DesktopEnv::Mate | DesktopEnv::Kde => {
            let _ = register_desktop_keybinding(binding, &desired_cmd, name);
        }
        DesktopEnv::Other => {}
    }
}
