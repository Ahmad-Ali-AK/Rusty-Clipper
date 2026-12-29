//! Rusty Clipper (Rust Edition) — Ultra-lightweight Windows 10 style clipboard manager for Linux Mint.

mod config;
mod css;
mod ffi;
mod hotkey;
mod settings;
mod storage;
mod x11;

use std::ffi::{c_char, c_int, c_ulong, c_void, CStr};
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use config::{default_data_dir, Config};
use css::{DARK_CSS, LIGHT_CSS};
use ffi::{
    add_class, connect_signal, cstr, gtk, remove_class, GdkEventButton, GdkEventKey, GdkRectangle,
    GDK_CONTROL_MASK, GDK_CURRENT_TIME, GDK_KEY_DELETE, GDK_KEY_DOWN, GDK_KEY_ESCAPE,
    GDK_KEY_F_LOWER, GDK_KEY_F_UPPER, GDK_KEY_KP_ENTER, GDK_KEY_P_LOWER, GDK_KEY_P_UPPER,
    GDK_KEY_RETURN, GDK_KEY_UP, GDK_MOD1_MASK, GDK_WINDOW_TYPE_HINT_UTILITY, GTK_ALIGN_START,
    GTK_ORIENTATION_HORIZONTAL, GTK_ORIENTATION_VERTICAL, GTK_POLICY_AUTOMATIC, GTK_POLICY_NEVER,
    GTK_SELECTION_SINGLE, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION, GTK_WINDOW_TOPLEVEL,
    PANGO_ELLIPSIZE_END, PANGO_WRAP_WORD_CHAR,
};
use hotkey::{ensure_desktop_keybinding, register_desktop_keybinding};
use settings::{show_settings_dialog, DialogWidgets};
use storage::{format_time_ago, image_digest, text_digest, HistoryItem, HistoryStore};
use x11::X11Helper;

pub const APP_NAME: &str = "Rusty Clipper";
pub const VERSION: &str = "3.9.3";
pub const AUTHOR: &str = "Ahmad Ali";
pub const GITHUB_URL: &str = "https://github.com/Ahmad-Ali-AK/Rusty-Clipper";
pub const DEDICATION: &str = "Made with Love from Pakistan 🇵🇰";

const POPUP_WIDTH: c_int = 360;
const POPUP_HEIGHT: c_int = 460;

struct AppState {
    config: Config,
    store: HistoryStore,
    x11: X11Helper,
    clipboard: *mut c_void,
    popup: *mut c_void,
    css_provider: *mut c_void,
    paused_banner: *mut c_void,
    search_box: *mut c_void,
    search_entry: *mut c_void,
    scroll: *mut c_void,
    listbox: *mut c_void,
    empty_label: *mut c_void,
    count_label: *mut c_void,
    tray_icon: *mut c_void,
    pause_menu_item: *mut c_void,
    settings_dialog: *mut c_void,
    search_visible: bool,
    suppress_focus_out: bool,
    suppress_list_release: bool,
    last_written_digest: Option<String>,
    last_active_window: c_ulong,
    bound_hotkey: Option<String>,
    displayed_items: Vec<HistoryItem>,
    row_widgets: Vec<(*mut c_void, i64)>,
    capture_timer_id: u32,
}

static mut APP: *mut AppState = std::ptr::null_mut();

unsafe fn app() -> &'static mut AppState { &mut *APP }
pub fn app_config() -> &'static Config { unsafe { &app().config } }
pub fn clear_settings_dialog() { unsafe { app().settings_dialog = std::ptr::null_mut(); } }

pub fn exec_path() -> String {
    if let Ok(appimg) = std::env::var("APPIMAGE") {
        if !appimg.is_empty() && PathBuf::from(&appimg).exists() {
            return appimg;
        }
    }
    if PathBuf::from("/usr/bin/rusty-clipper").exists() {
        "/usr/bin/rusty-clipper".to_string()
    } else {
        std::env::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| "/usr/bin/rusty-clipper".to_string())
    }
}

fn icon_path() -> &'static str {
    if PathBuf::from("/usr/share/icons/hicolor/scalable/apps/rusty-clipper.svg").exists() {
        "/usr/share/icons/hicolor/scalable/apps/rusty-clipper.svg"
    } else {
        "edit-paste-symbolic"
    }
}

extern "C" {
    fn getuid() -> u32;
}

fn socket_path() -> PathBuf {
    if let Ok(rt) = std::env::var("XDG_RUNTIME_DIR") {
        let p = PathBuf::from(rt);
        if p.is_dir() {
            return p.join("rusty-clipper.sock");
        }
    }
    PathBuf::from(format!("/tmp/rusty-clipper-{}.sock", unsafe { getuid() }))
}

fn send_ipc(cmd: &str) -> bool {
    let sp = socket_path();
    if !sp.exists() {
        return false;
    }
    if let Ok(mut s) = UnixStream::connect(&sp) {
        let _ = s.set_write_timeout(Some(Duration::from_millis(500)));
        return s.write_all(cmd.as_bytes()).is_ok();
    }
    false
}

unsafe fn bind_hotkey(keystr: &str) {
    let a = app();
    let g = gtk();
    if let Some(unbind) = g.keybinder_unbind {
        if let Some(old) = a.bound_hotkey.take() {
            unbind(cstr(&old).as_ptr(), on_hotkey_triggered);
        }
    }
    if let Some(bind) = g.keybinder_bind {
        if bind(cstr(keystr).as_ptr(), on_hotkey_triggered, std::ptr::null_mut()) != 0 {
            a.bound_hotkey = Some(keystr.to_string());
        }
    }
}

extern "C" fn on_hotkey_triggered(_k: *const c_char, _d: *mut c_void) {
    unsafe { (gtk().g_idle_add)(idle_toggle_popup, std::ptr::null_mut()); }
}
extern "C" fn idle_toggle_popup(_d: *mut c_void) -> c_int { unsafe { toggle_popup(); } 0 }
extern "C" fn idle_show_popup(_d: *mut c_void) -> c_int { unsafe { show_popup(); } 0 }
extern "C" fn idle_open_settings(_d: *mut c_void) -> c_int { unsafe { open_settings(0); } 0 }
extern "C" fn idle_open_about(_d: *mut c_void) -> c_int { unsafe { open_settings(1); } 0 }
extern "C" fn idle_quit(_d: *mut c_void) -> c_int {
    unsafe {
        let _ = std::fs::remove_file(socket_path());
        (gtk().gtk_main_quit)();
    }
    0
}
extern "C" fn idle_capture_clipboard(_d: *mut c_void) -> c_int {
    unsafe {
        app().capture_timer_id = 0;
        capture_clipboard();
    }
    0
}

unsafe fn apply_theme() {
    let a = app();
    let css = if a.config.theme == "light" { LIGHT_CSS } else { DARK_CSS };
    (gtk().gtk_css_provider_load_from_data)(a.css_provider, cstr(css).as_ptr(), css.len() as isize, std::ptr::null_mut());
}

unsafe fn sync_tray() {
    let a = app();
    let g = gtk();
    if !a.pause_menu_item.is_null() {
        let active = (g.gtk_check_menu_item_get_active)(a.pause_menu_item) != 0;
        if active != a.config.paused {
            (g.gtk_check_menu_item_set_active)(a.pause_menu_item, a.config.paused as c_int);
        }
    }
    if !a.tray_icon.is_null() {
        if let Some(set_tip) = g.xapp_status_icon_set_tooltip_text {
            let tip = if a.config.paused {
                "Rusty Clipper (Paused) — Press Win+V for history"
            } else {
                "Rusty Clipper — Press Win+V for clipboard history"
            };
            set_tip(a.tray_icon, cstr(tip).as_ptr());
        }
        if let Some(set_vis) = g.xapp_status_icon_set_visible {
            set_vis(a.tray_icon, a.config.show_tray as c_int);
        }
    }
}

pub unsafe fn apply_settings_from_dialog(w: &DialogWidgets) {
    let g = gtk();
    let a = app();
    let raw_hk = (g.gtk_entry_get_text)(w.hotkey_entry);
    let hk = if raw_hk.is_null() {
        "<Super>v".to_string()
    } else {
        CStr::from_ptr(raw_hk).to_string_lossy().trim().to_string()
    };
    a.config.hotkey = if hk.is_empty() { "<Super>v".to_string() } else { hk };
    let raw_theme = (g.gtk_combo_box_get_active_id)(w.theme_combo);
    if !raw_theme.is_null() {
        a.config.theme = CStr::from_ptr(raw_theme).to_string_lossy().into_owned();
    }
    a.config.max_items = (g.gtk_spin_button_get_value_as_int)(w.max_spin).max(10) as usize;
    a.config.ttl_minutes = (g.gtk_spin_button_get_value_as_int)(w.ttl_spin).max(0) as u64;
    a.config.auto_paste = (g.gtk_toggle_button_get_active)(w.auto_paste_chk) != 0;
    a.config.terminal_shift_paste = (g.gtk_toggle_button_get_active)(w.term_paste_chk) != 0;
    a.config.open_at_cursor = (g.gtk_toggle_button_get_active)(w.cursor_chk) != 0;
    a.config.show_tray = (g.gtk_toggle_button_get_active)(w.tray_chk) != 0;
    a.config.save();

    bind_hotkey(&a.config.hotkey);
    let exec_cmd = format!("{} --toggle", exec_path());
    let _ = register_desktop_keybinding(&a.config.hotkey, &exec_cmd, &format!("{APP_NAME} Clipboard History"));
    a.store.prune_expired(a.config.ttl_minutes);
    a.store.trim(a.config.max_items);
    apply_theme();
    sync_tray();
}

extern "C" fn on_ttl_tick(_d: *mut c_void) -> c_int {
    unsafe {
        let a = app();
        let deleted = a.store.prune_expired(a.config.ttl_minutes);
        if deleted > 0 && (gtk().gtk_widget_get_visible)(a.popup) != 0 {
            refresh_list();
        }
    }
    1
}

unsafe fn open_settings(initial_tab: c_int) {
    let a = app();
    if !a.settings_dialog.is_null() && (gtk().gtk_widget_get_visible)(a.settings_dialog) != 0 {
        (gtk().gtk_window_present)(a.settings_dialog);
        return;
    }
    a.settings_dialog = show_settings_dialog(initial_tab);
}

unsafe fn capture_clipboard() {
    let a = app();
    let g = gtk();
    if a.config.paused {
        return;
    }

    // 1) Try text first
    let p = (g.gtk_clipboard_wait_for_text)(a.clipboard);
    if !p.is_null() {
        let text = CStr::from_ptr(p).to_string_lossy().into_owned();
        (g.g_free)(p as *mut c_void);
        if !text.is_empty() {
            let digest = text_digest(&text);
            if a.last_written_digest.as_deref() == Some(digest.as_str()) {
                a.last_written_digest = None;
                return;
            }
            let _ = a.store.add_text(&text, a.config.max_items, a.config.max_text_bytes, a.config.ignore_whitespace_only);
            return;
        }
    }

    // 2) Try image / screenshot from clipboard
    if let (Some(wait_img), Some(get_w), Some(get_h), Some(save_pb)) = (
        g.gtk_clipboard_wait_for_image,
        g.gdk_pixbuf_get_width,
        g.gdk_pixbuf_get_height,
        g.gdk_pixbuf_save,
    ) {
        let pixbuf = wait_img(a.clipboard);
        if !pixbuf.is_null() {
            let w = get_w(pixbuf);
            let h = get_h(pixbuf);
            if w > 0 && h > 0 {
                let digest = if let (Some(get_px), Some(get_len)) = (g.gdk_pixbuf_get_pixels, g.gdk_pixbuf_get_byte_length) {
                    let px = get_px(pixbuf);
                    let len = get_len(pixbuf);
                    if !px.is_null() && len > 0 {
                        image_digest(std::slice::from_raw_parts(px, len), w, h)
                    } else {
                        image_digest(&[], w, h)
                    }
                } else {
                    image_digest(&[], w, h)
                };

                if a.last_written_digest.as_deref() == Some(digest.as_str()) {
                    a.last_written_digest = None;
                    (g.g_object_unref)(pixbuf);
                    return;
                }

                let short = &digest[..16];
                let file_name = format!("{short}.png");
                let thumb_name = format!("{short}_thumb.png");
                let full_path = a.store.images_dir().join(&file_name);
                let thumb_path = a.store.images_dir().join(&thumb_name);
                let png_type = cstr("png");
                let mut err: *mut c_void = std::ptr::null_mut();

                let saved = if full_path.exists() {
                    1
                } else {
                    save_pb(pixbuf, cstr(&full_path.to_string_lossy()).as_ptr(), png_type.as_ptr(), &mut err, std::ptr::null::<c_char>())
                };

                if saved != 0 {
                    if !thumb_path.exists() {
                        if let Some(scale) = g.gdk_pixbuf_scale_simple {
                            let max_w = 280.0;
                            let max_h = 110.0;
                            let ratio = (max_w / w as f64).min(max_h / h as f64).min(1.0);
                            let tw = ((w as f64 * ratio) as c_int).max(1);
                            let th = ((h as f64 * ratio) as c_int).max(1);
                            let scaled = scale(pixbuf, tw, th, 2); // GDK_INTERP_BILINEAR = 2
                            if !scaled.is_null() {
                                let mut terr: *mut c_void = std::ptr::null_mut();
                                let _ = save_pb(scaled, cstr(&thumb_path.to_string_lossy()).as_ptr(), png_type.as_ptr(), &mut terr, std::ptr::null::<c_char>());
                                (g.g_object_unref)(scaled);
                            }
                        }
                    }
                    let byte_size = std::fs::metadata(&full_path).map(|m| m.len() as i64).unwrap_or(0);
                    let _ = a.store.add_image(&file_name, &thumb_name, w, h, &digest, byte_size, a.config.max_items);
                }
            }
            (g.g_object_unref)(pixbuf);
        }
    }
}

extern "C" fn on_clipboard_owner_change(_cb: *mut c_void, _ev: *mut c_void, _d: *mut c_void) {
    unsafe {
        let a = app();
        if !a.config.paused {
            if a.capture_timer_id != 0 {
                (gtk().g_source_remove)(a.capture_timer_id);
            }
            a.capture_timer_id = (gtk().g_timeout_add)(40, idle_capture_clipboard, std::ptr::null_mut());
        }
    }
}

unsafe fn position_near_cursor() {
    let a = app();
    let g = gtk();
    let display = (g.gdk_display_get_default)();
    if display.is_null() { return; }
    let seat = (g.gdk_display_get_default_seat)(display);
    if seat.is_null() { return; }
    let pointer = (g.gdk_seat_get_pointer)(seat);
    if pointer.is_null() { return; }

    let (mut px, mut py) = (0, 0);
    let mut screen: *mut c_void = std::ptr::null_mut();
    (g.gdk_device_get_position)(pointer, &mut screen, &mut px, &mut py);
    let mut mon = (g.gdk_display_get_monitor_at_point)(display, px, py);
    if mon.is_null() {
        mon = (g.gdk_display_get_primary_monitor)(display);
    }
    if mon.is_null() {
        (g.gtk_window_move)(a.popup, px, py);
        return;
    }
    let mut work = GdkRectangle::default();
    (g.gdk_monitor_get_workarea)(mon, &mut work);
    if !a.config.open_at_cursor {
        (g.gtk_window_move)(a.popup, work.x + (work.width - POPUP_WIDTH) / 2, work.y + (work.height - POPUP_HEIGHT) / 2);
        return;
    }
    let margin = 12;
    let mut x = px + 8;
    let mut y = py + 8;
    if x + POPUP_WIDTH > work.x + work.width - margin { x = work.x + work.width - POPUP_WIDTH - margin; }
    if y + POPUP_HEIGHT > work.y + work.height - margin { y = work.y + work.height - POPUP_HEIGHT - margin; }
    if x < work.x + margin { x = work.x + margin; }
    if y < work.y + margin { y = work.y + margin; }
    (g.gtk_window_move)(a.popup, x, y);
}

unsafe fn set_search_visible(show: bool) {
    let a = app();
    let g = gtk();
    a.search_visible = show;
    if show {
        (g.gtk_widget_set_no_show_all)(a.search_box, 0);
        (g.gtk_widget_show_all)(a.search_box);
        (g.gtk_widget_set_can_focus)(a.search_entry, 1);
        (g.gtk_widget_grab_focus)(a.search_entry);
    } else {
        (g.gtk_entry_set_text)(a.search_entry, cstr("").as_ptr());
        (g.gtk_widget_hide)(a.search_box);
        (g.gtk_widget_set_no_show_all)(a.search_box, 1);
        if !a.displayed_items.is_empty() {
            (g.gtk_widget_grab_focus)(a.listbox);
        }
    }
}

unsafe fn clear_listbox() {
    let a = app();
    let g = gtk();
    let list = (g.gtk_container_get_children)(a.listbox);
    let mut cur = list;
    while !cur.is_null() {
        (g.gtk_container_remove)(a.listbox, (*cur).data);
        cur = (*cur).next;
    }
    if !list.is_null() {
        (g.g_list_free)(list);
    }
    a.row_widgets.clear();
    a.displayed_items.clear();
}

unsafe fn refresh_list() {
    let a = app();
    let g = gtk();
    clear_listbox();

    if a.config.paused {
        (g.gtk_widget_show)(a.paused_banner);
    } else {
        (g.gtk_widget_hide)(a.paused_banner);
    }

    let query = if a.search_visible {
        let p = (g.gtk_entry_get_text)(a.search_entry);
        if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
    } else {
        String::new()
    };

    a.store.prune_expired(a.config.ttl_minutes);
    let items = a.store.list_items(&query, a.config.pinned_on_top, a.config.max_items + 100);
    let (total, pinned) = a.store.stats();
    let count_text = if pinned > 0 {
        format!("{total} item{} ({pinned} pinned)", if total == 1 { "" } else { "s" })
    } else {
        format!("{total} item{}", if total == 1 { "" } else { "s" })
    };
    (g.gtk_label_set_text)(a.count_label, cstr(&count_text).as_ptr());

    if items.is_empty() {
        let msg = if query.trim().is_empty() {
            "Your clipboard history is empty.\nCopy text to see it here.".to_string()
        } else {
            format!("No matches for “{}”", query.trim())
        };
        (g.gtk_label_set_text)(a.empty_label, cstr(&msg).as_ptr());
        (g.gtk_widget_hide)(a.scroll);
        (g.gtk_widget_show)(a.empty_label);
        return;
    }

    (g.gtk_widget_hide)(a.empty_label);
    (g.gtk_widget_show)(a.scroll);

    for item in items {
        let row = (g.gtk_list_box_row_new)();
        add_class(row, "rusty-clipper-row");
        if item.pinned { add_class(row, "pinned"); }

        let outer = (g.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 6);
        add_class(outer, "rusty-clipper-card-inner");

        let content_box = (g.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 4);
        (g.gtk_widget_set_hexpand)(content_box, 1);

        if item.kind == "image" {
            let mut rendered_thumb = false;
            if let (Some(tname), Some(load_pb), Some(img_new)) = (
                item.thumb_name.as_deref(),
                g.gdk_pixbuf_new_from_file,
                g.gtk_image_new_from_pixbuf,
            ) {
                let tpath = a.store.images_dir().join(tname);
                if tpath.exists() {
                    let mut err: *mut c_void = std::ptr::null_mut();
                    let pb = load_pb(cstr(&tpath.to_string_lossy()).as_ptr(), &mut err);
                    if !pb.is_null() {
                        let img = img_new(pb);
                        (g.gtk_widget_set_halign)(img, GTK_ALIGN_START);
                        add_class(img, "rusty-clipper-thumb");
                        (g.gtk_box_pack_start)(content_box, img, 0, 0, 0);
                        (g.g_object_unref)(pb);
                        rendered_thumb = true;
                    }
                }
            }
            if !rendered_thumb {
                let lbl = (g.gtk_label_new)(cstr(&item.preview).as_ptr());
                (g.gtk_label_set_xalign)(lbl, 0.0);
                add_class(lbl, "rusty-clipper-text");
                (g.gtk_box_pack_start)(content_box, lbl, 0, 0, 0);
            }
        } else {
            let lbl = (g.gtk_label_new)(cstr(&item.preview).as_ptr());
            (g.gtk_label_set_xalign)(lbl, 0.0);
            (g.gtk_label_set_yalign)(lbl, 0.0);
            (g.gtk_label_set_line_wrap)(lbl, 1);
            (g.gtk_label_set_line_wrap_mode)(lbl, PANGO_WRAP_WORD_CHAR);
            (g.gtk_label_set_lines)(lbl, 3);
            (g.gtk_label_set_max_width_chars)(lbl, 38);
            (g.gtk_label_set_ellipsize)(lbl, PANGO_ELLIPSIZE_END);
            add_class(lbl, "rusty-clipper-text");
            (g.gtk_box_pack_start)(content_box, lbl, 0, 0, 0);
        }

        let meta_row = (g.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 6);
        if item.pinned {
            let pb = (g.gtk_label_new)(cstr("PINNED").as_ptr());
            add_class(pb, "rusty-clipper-pin-badge");
            (g.gtk_box_pack_start)(meta_row, pb, 0, 0, 0);
        }
        let meta_text = if item.kind == "image" {
            format!("{} · Image {}×{}", format_time_ago(item.created_at), item.width, item.height)
        } else {
            format!("{} · {} chars", format_time_ago(item.created_at), item.content.chars().count())
        };
        let meta = (g.gtk_label_new)(cstr(&meta_text).as_ptr());
        (g.gtk_label_set_xalign)(meta, 0.0);
        add_class(meta, "rusty-clipper-meta");
        (g.gtk_box_pack_start)(meta_row, meta, 0, 0, 0);
        (g.gtk_box_pack_start)(content_box, meta_row, 0, 0, 0);
        (g.gtk_box_pack_start)(outer, content_box, 1, 1, 0);

        let actions = (g.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 2);
        (g.gtk_widget_set_valign)(actions, GTK_ALIGN_START);

        let pin_btn = (g.gtk_button_new_with_label)(cstr(if item.pinned { "●" } else { "○" }).as_ptr());
        (g.gtk_widget_set_tooltip_text)(pin_btn, cstr(if item.pinned { "Unpin item (Pinned)" } else { "Pin item (Unpinned)" }).as_ptr());
        (g.gtk_widget_set_can_focus)(pin_btn, 0);
        add_class(pin_btn, "rusty-clipper-action-btn");
        if item.pinned {
            add_class(pin_btn, "active-pin");
        } else {
            add_class(pin_btn, "unpinned-pin");
        }
        connect_signal(pin_btn, "clicked", on_pin_clicked as *const c_void, item.id as *mut c_void);
        connect_signal(pin_btn, "button-press-event", on_action_btn_press as *const c_void, std::ptr::null_mut());
        connect_signal(pin_btn, "button-release-event", on_pin_btn_release as *const c_void, item.id as *mut c_void);
        (g.gtk_box_pack_start)(actions, pin_btn, 0, 0, 0);

        let del_btn = (g.gtk_button_new_with_label)(cstr("✕").as_ptr());
        (g.gtk_widget_set_tooltip_text)(del_btn, cstr("Delete item").as_ptr());
        (g.gtk_widget_set_can_focus)(del_btn, 0);
        add_class(del_btn, "rusty-clipper-action-btn");
        add_class(del_btn, "danger");
        connect_signal(del_btn, "clicked", on_del_clicked as *const c_void, item.id as *mut c_void);
        connect_signal(del_btn, "button-press-event", on_action_btn_press as *const c_void, std::ptr::null_mut());
        connect_signal(del_btn, "button-release-event", on_del_btn_release as *const c_void, item.id as *mut c_void);
        (g.gtk_box_pack_start)(actions, del_btn, 0, 0, 0);

        (g.gtk_box_pack_end)(outer, actions, 0, 0, 0);
        (g.gtk_container_add)(row, outer);
        (g.gtk_container_add)(a.listbox, row);

        a.row_widgets.push((row, item.id));
        a.displayed_items.push(item);
    }

    (g.gtk_widget_show_all)(a.listbox);
    let first = (g.gtk_list_box_get_row_at_index)(a.listbox, 0);
    if !first.is_null() {
        (g.gtk_list_box_select_row)(a.listbox, first);
    }
}

unsafe fn find_item_for_row(row: *mut c_void) -> Option<HistoryItem> {
    let a = app();
    let id = a.row_widgets.iter().find(|(r, _)| *r == row).map(|(_, id)| *id)?;
    a.displayed_items.iter().find(|i| i.id == id).cloned()
}

unsafe fn activate_item(item: &HistoryItem, paste: bool) {
    let a = app();
    let g = gtk();
    (g.gtk_widget_hide)(a.popup);

    a.last_written_digest = Some(item.digest.clone());
    if item.kind == "image" {
        if let (Some(load_pb), Some(set_img)) = (g.gdk_pixbuf_new_from_file, g.gtk_clipboard_set_image) {
            let full_path = a.store.images_dir().join(&item.content);
            let mut err: *mut c_void = std::ptr::null_mut();
            let pb = load_pb(cstr(&full_path.to_string_lossy()).as_ptr(), &mut err);
            if !pb.is_null() {
                set_img(a.clipboard, pb);
                (g.gtk_clipboard_store)(a.clipboard);
                (g.g_object_unref)(pb);
            }
        }
    } else {
        (g.gtk_clipboard_set_text)(a.clipboard, item.content.as_ptr() as *const c_char, item.content.len() as c_int);
        (g.gtk_clipboard_store)(a.clipboard);
    }

    if paste && a.config.auto_paste {
        let target = a.last_active_window;
        (g.g_timeout_add)(110, on_delayed_paste, target as *mut c_void);
    }
}

extern "C" fn on_delayed_paste(data: *mut c_void) -> c_int {
    unsafe {
        let a = app();
        a.x11.focus_and_paste(data as c_ulong, a.config.terminal_shift_paste);
    }
    0
}

unsafe fn show_popup() {
    let a = app();
    let g = gtk();
    if (g.gtk_widget_get_visible)(a.popup) == 0 {
        a.last_active_window = a.x11.get_active_window();
    }
    a.suppress_list_release = false;
    set_search_visible(false);
    refresh_list();
    position_near_cursor();
    (g.gtk_window_set_skip_taskbar_hint)(a.popup, 1);
    (g.gtk_window_set_skip_pager_hint)(a.popup, 1);
    (g.gtk_window_set_keep_above)(a.popup, 1);
    (g.gtk_widget_show_all)(a.popup);
    if !a.config.paused { (g.gtk_widget_hide)(a.paused_banner); }
    if !a.search_visible { (g.gtk_widget_hide)(a.search_box); }
    if a.displayed_items.is_empty() { (g.gtk_widget_hide)(a.scroll); } else { (g.gtk_widget_hide)(a.empty_label); }

    let gw = (g.gtk_widget_get_window)(a.popup);
    if !gw.is_null() {
        (g.gdk_window_set_skip_taskbar_hint)(gw, 1);
        (g.gdk_window_set_skip_pager_hint)(gw, 1);
        (g.gdk_window_raise)(gw);
        (g.gdk_window_focus)(gw, GDK_CURRENT_TIME);
    }
    (g.gtk_window_present_with_time)(a.popup, GDK_CURRENT_TIME);
    (g.gtk_widget_grab_focus)(a.popup);
    if !a.displayed_items.is_empty() {
        (g.gtk_widget_grab_focus)(a.listbox);
    }
}

unsafe fn toggle_popup() {
    let a = app();
    if (gtk().gtk_widget_get_visible)(a.popup) != 0 {
        (gtk().gtk_widget_hide)(a.popup);
    } else {
        show_popup();
    }
}

extern "C" fn on_action_btn_press(_w: *mut c_void, _ev: *mut c_void, _d: *mut c_void) -> c_int {
    unsafe { app().suppress_list_release = true; }
    1
}
extern "C" fn on_pin_btn_release(_w: *mut c_void, ev: *mut GdkEventButton, data: *mut c_void) -> c_int {
    unsafe {
        if (*ev).button != 1 { return 0; }
        app().suppress_list_release = false;
        app().store.toggle_pin(data as i64);
        refresh_list();
    }
    1
}
extern "C" fn on_del_btn_release(_w: *mut c_void, ev: *mut GdkEventButton, data: *mut c_void) -> c_int {
    unsafe {
        if (*ev).button != 1 { return 0; }
        app().suppress_list_release = false;
        app().store.delete_item(data as i64);
        refresh_list();
    }
    1
}
extern "C" fn on_delete_event(_w: *mut c_void, _ev: *mut c_void, _d: *mut c_void) -> c_int {
    unsafe { (gtk().gtk_widget_hide)(app().popup) };
    1
}
extern "C" fn on_pin_clicked(btn: *mut c_void, data: *mut c_void) {
    unsafe {
        let id = data as i64;
        let pinned = app().store.toggle_pin(id);
        if pinned {
            remove_class(btn, "unpinned-pin");
            add_class(btn, "active-pin");
        } else {
            remove_class(btn, "active-pin");
            add_class(btn, "unpinned-pin");
        }
        refresh_list();
    }
}
extern "C" fn on_del_clicked(_b: *mut c_void, data: *mut c_void) {
    unsafe { app().store.delete_item(data as i64); refresh_list(); }
}
extern "C" fn on_clear_clicked(_b: *mut c_void, _d: *mut c_void) {
    unsafe { app().store.clear_unpinned(); refresh_list(); }
}
extern "C" fn on_search_toggle_clicked(_b: *mut c_void, _d: *mut c_void) {
    unsafe { set_search_visible(!app().search_visible); }
}
extern "C" fn on_settings_btn_clicked(_b: *mut c_void, _d: *mut c_void) {
    unsafe {
        let a = app();
        a.suppress_focus_out = true;
        (gtk().gtk_widget_hide)(a.popup);
        a.suppress_focus_out = false;
        open_settings(0);
    }
}
extern "C" fn on_about_btn_clicked(_b: *mut c_void, _d: *mut c_void) {
    unsafe {
        let a = app();
        a.suppress_focus_out = true;
        (gtk().gtk_widget_hide)(a.popup);
        a.suppress_focus_out = false;
        open_settings(1);
    }
}
extern "C" fn on_search_changed(_e: *mut c_void, _d: *mut c_void) { unsafe { refresh_list() }; }
extern "C" fn on_search_activate(_e: *mut c_void, _d: *mut c_void) {
    unsafe {
        let row = (gtk().gtk_list_box_get_selected_row)(app().listbox);
        if !row.is_null() {
            if let Some(item) = find_item_for_row(row) { activate_item(&item, true); }
        }
    }
}
extern "C" fn on_list_button_release(_w: *mut c_void, ev: *mut GdkEventButton, _d: *mut c_void) -> c_int {
    unsafe {
        let a = app();
        if a.suppress_list_release {
            a.suppress_list_release = false;
            return 0;
        }
        if (*ev).button != 1 { return 0; }
        let row = (gtk().gtk_list_box_get_row_at_y)(a.listbox, (*ev).y as c_int);
        if row.is_null() { return 0; }
        let ctrl = ((*ev).state & GDK_CONTROL_MASK) != 0;
        (gtk().gtk_list_box_select_row)(a.listbox, row);
        if let Some(item) = find_item_for_row(row) { activate_item(&item, !ctrl); }
    }
    1
}
extern "C" fn on_focus_out(_w: *mut c_void, _ev: *mut c_void, _d: *mut c_void) -> c_int {
    unsafe {
        if !app().suppress_focus_out {
            (gtk().g_timeout_add)(80, on_check_hide, std::ptr::null_mut());
        }
    }
    0
}
extern "C" fn on_check_hide(_d: *mut c_void) -> c_int {
    unsafe {
        let a = app();
        let g = gtk();
        if (g.gtk_widget_get_visible)(a.popup) != 0
            && (g.gtk_window_is_active)(a.popup) == 0
            && !a.suppress_focus_out
        {
            (g.gtk_widget_hide)(a.popup);
        }
    }
    0
}

unsafe fn move_selection(delta: isize) {
    let a = app();
    let g = gtk();
    let count = a.row_widgets.len();
    if count == 0 { return; }
    let cur = (g.gtk_list_box_get_selected_row)(a.listbox);
    let idx = a.row_widgets.iter().position(|(r, _)| *r == cur)
        .map(|i| (i as isize + delta).clamp(0, count as isize - 1) as usize)
        .unwrap_or(0);
    let target = a.row_widgets[idx].0;
    (g.gtk_list_box_select_row)(a.listbox, target);

    let mut alloc = GdkRectangle::default();
    (g.gtk_widget_get_allocation)(target, &mut alloc);
    let vadj = (g.gtk_scrolled_window_get_vadjustment)(a.scroll);
    if !vadj.is_null() {
        let top = alloc.y as f64;
        let bottom = (alloc.y + alloc.height) as f64;
        let val = (g.gtk_adjustment_get_value)(vadj);
        let page = (g.gtk_adjustment_get_page_size)(vadj);
        if top < val {
            (g.gtk_adjustment_set_value)(vadj, (top - 6.0).max(0.0));
        } else if bottom > val + page {
            (g.gtk_adjustment_set_value)(vadj, bottom - page + 8.0);
        }
    }
}

extern "C" fn on_key_press(_w: *mut c_void, ev: *mut GdkEventKey, _d: *mut c_void) -> c_int {
    unsafe {
        let a = app();
        let g = gtk();
        let kv = (*ev).keyval;
        let ctrl = ((*ev).state & GDK_CONTROL_MASK) != 0;
        let alt = ((*ev).state & GDK_MOD1_MASK) != 0;

        if kv == GDK_KEY_ESCAPE {
            if a.search_visible {
                let p = (g.gtk_entry_get_text)(a.search_entry);
                if !p.is_null() && !CStr::from_ptr(p).to_bytes().is_empty() {
                    (g.gtk_entry_set_text)(a.search_entry, cstr("").as_ptr());
                    return 1;
                }
            }
            (g.gtk_widget_hide)(a.popup);
            return 1;
        }
        if ctrl && (kv == GDK_KEY_F_LOWER || kv == GDK_KEY_F_UPPER) { set_search_visible(true); return 1; }
        if kv == GDK_KEY_DOWN { move_selection(1); return 1; }
        if kv == GDK_KEY_UP { move_selection(-1); return 1; }
        if kv == GDK_KEY_RETURN || kv == GDK_KEY_KP_ENTER {
            let row = (g.gtk_list_box_get_selected_row)(a.listbox);
            if !row.is_null() {
                if let Some(item) = find_item_for_row(row) { activate_item(&item, !ctrl); }
            }
            return 1;
        }
        if kv == GDK_KEY_DELETE && (g.gtk_widget_has_focus)(a.search_entry) == 0 {
            let row = (g.gtk_list_box_get_selected_row)(a.listbox);
            if let Some(item) = find_item_for_row(row) { a.store.delete_item(item.id); refresh_list(); }
            return 1;
        }
        if alt && (kv == GDK_KEY_P_LOWER || kv == GDK_KEY_P_UPPER) {
            let row = (g.gtk_list_box_get_selected_row)(a.listbox);
            if let Some(item) = find_item_for_row(row) { a.store.toggle_pin(item.id); refresh_list(); }
            return 1;
        }
        if !ctrl && !alt && (g.gtk_widget_has_focus)(a.search_entry) == 0 {
            let u = (g.gdk_keyval_to_unicode)(kv);
            if u >= 32 && u != 127 {
                if let Some(ch) = char::from_u32(u) {
                    set_search_visible(true);
                    let cur = CStr::from_ptr((g.gtk_entry_get_text)(a.search_entry)).to_string_lossy();
                    let next = format!("{cur}{ch}");
                    (g.gtk_entry_set_text)(a.search_entry, cstr(&next).as_ptr());
                    (g.gtk_editable_set_position)(a.search_entry, -1);
                    return 1;
                }
            }
        }
    }
    0
}

extern "C" fn on_tray_activate(_i: *mut c_void, button: u32, _t: u32, _d: *mut c_void) {
    if button == 1 { unsafe { toggle_popup() }; }
}
extern "C" fn on_menu_open(_i: *mut c_void, _d: *mut c_void) { unsafe { toggle_popup() } }
extern "C" fn on_menu_pause(item: *mut c_void, _d: *mut c_void) {
    unsafe {
        let a = app();
        let active = (gtk().gtk_check_menu_item_get_active)(item) != 0;
        if a.config.paused != active {
            a.config.paused = active;
            a.config.save();
            sync_tray();
            if (gtk().gtk_widget_get_visible)(a.popup) != 0 { refresh_list(); }
        }
    }
}
extern "C" fn on_menu_clear(_i: *mut c_void, _d: *mut c_void) {
    unsafe {
        app().store.clear_unpinned();
        if (gtk().gtk_widget_get_visible)(app().popup) != 0 { refresh_list(); }
    }
}
extern "C" fn on_menu_settings(_i: *mut c_void, _d: *mut c_void) { unsafe { open_settings(0) } }
extern "C" fn on_menu_about(_i: *mut c_void, _d: *mut c_void) { unsafe { open_settings(1) } }
extern "C" fn on_menu_quit(_i: *mut c_void, _d: *mut c_void) {
    unsafe {
        let _ = std::fs::remove_file(socket_path());
        (gtk().gtk_main_quit)();
    }
}

fn start_ipc_server() {
    let sp = socket_path();
    let _ = std::fs::remove_file(&sp);
    let Ok(listener) = UnixListener::bind(&sp) else { return; };
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut conn) = stream else { continue };
            let mut buf = [0u8; 64];
            if let Ok(n) = conn.read(&mut buf) {
                let cmd = String::from_utf8_lossy(&buf[..n]).trim().to_string();
                unsafe {
                    match cmd.as_str() {
                        "toggle" => { (gtk().g_idle_add)(idle_toggle_popup, std::ptr::null_mut()); }
                        "show" => { (gtk().g_idle_add)(idle_show_popup, std::ptr::null_mut()); }
                        "settings" => { (gtk().g_idle_add)(idle_open_settings, std::ptr::null_mut()); }
                        "about" => { (gtk().g_idle_add)(idle_open_about, std::ptr::null_mut()); }
                        "quit" => { (gtk().g_idle_add)(idle_quit, std::ptr::null_mut()); }
                        _ => {}
                    }
                }
            }
        }
    });
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version") {
        println!("{APP_NAME} v{VERSION} (Rust) — {AUTHOR} — {GITHUB_URL}");
        return;
    }
    if args.iter().any(|a| a == "--quit") {
        let _ = send_ipc("quit");
        return;
    }
    let start_mode = if args.iter().any(|a| a == "--toggle") {
        if send_ipc("toggle") { return; }
        "show"
    } else if args.iter().any(|a| a == "--show") {
        if send_ipc("show") { return; }
        "show"
    } else if args.iter().any(|a| a == "--settings") {
        if send_ipc("settings") { return; }
        "settings"
    } else if args.iter().any(|a| a == "--about") {
        if send_ipc("about") { return; }
        "about"
    } else {
        if send_ipc("toggle") { return; }
        "hidden"
    };

    unsafe {
        let g = gtk();
        let mut argc: c_int = 0;
        let mut argv: *mut *mut c_char = std::ptr::null_mut();
        (g.gtk_init)(&mut argc, &mut argv);
        if let Some(kb_init) = g.keybinder_init { kb_init(); }

        let config = Config::load();
        let store = HistoryStore::open(&default_data_dir());
        let x11 = X11Helper::open();
        let atom = (g.gdk_atom_intern)(cstr("CLIPBOARD").as_ptr(), 0);
        let clipboard = (g.gtk_clipboard_get)(atom);

        let popup = (g.gtk_window_new)(GTK_WINDOW_TOPLEVEL);
        (g.gtk_widget_set_name)(popup, cstr("rusty-clipper-popup").as_ptr());
        (g.gtk_window_set_title)(popup, cstr("Clipboard").as_ptr());
        (g.gtk_window_set_decorated)(popup, 0);
        (g.gtk_window_set_resizable)(popup, 0);
        (g.gtk_window_set_skip_taskbar_hint)(popup, 1);
        (g.gtk_window_set_skip_pager_hint)(popup, 1);
        (g.gtk_window_set_keep_above)(popup, 1);
        (g.gtk_window_set_accept_focus)(popup, 1);
        (g.gtk_window_set_focus_on_map)(popup, 1);
        (g.gtk_window_set_type_hint)(popup, GDK_WINDOW_TYPE_HINT_UTILITY);
        (g.gtk_window_set_default_size)(popup, POPUP_WIDTH, POPUP_HEIGHT);
        (g.gtk_widget_set_size_request)(popup, POPUP_WIDTH, POPUP_HEIGHT);
        (g.gtk_widget_set_app_paintable)(popup, 1);
        (g.gtk_window_stick)(popup);

        let css_provider = (g.gtk_css_provider_new)();
        let screen = (g.gtk_widget_get_screen)(popup);
        if !screen.is_null() {
            let visual = (g.gdk_screen_get_rgba_visual)(screen);
            if !visual.is_null() && (g.gdk_screen_is_composited)(screen) != 0 {
                (g.gtk_widget_set_visual)(popup, visual);
            }
            (g.gtk_style_context_add_provider_for_screen)(
                screen, css_provider, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let root = (g.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 0);
        (g.gtk_container_add)(popup, root);

        let header = (g.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 4);
        (g.gtk_widget_set_name)(header, cstr("rusty-clipper-header").as_ptr());
        let title = (g.gtk_label_new)(cstr("Clipboard").as_ptr());
        (g.gtk_widget_set_name)(title, cstr("rusty-clipper-title").as_ptr());
        (g.gtk_label_set_xalign)(title, 0.0);
        (g.gtk_box_pack_start)(header, title, 1, 1, 0);

        let search_btn = (g.gtk_button_new_with_label)(cstr("⌕").as_ptr());
        (g.gtk_widget_set_tooltip_text)(search_btn, cstr("Search history (Ctrl+F)").as_ptr());
        (g.gtk_widget_set_can_focus)(search_btn, 0);
        add_class(search_btn, "rusty-clipper-header-btn");
        connect_signal(search_btn, "clicked", on_search_toggle_clicked as *const c_void, std::ptr::null_mut());
        (g.gtk_box_pack_end)(header, search_btn, 0, 0, 0);

        let about_btn = (g.gtk_button_new_with_label)(cstr("ⓘ").as_ptr());
        (g.gtk_widget_set_tooltip_text)(about_btn, cstr("About Rusty Clipper").as_ptr());
        (g.gtk_widget_set_can_focus)(about_btn, 0);
        add_class(about_btn, "rusty-clipper-header-btn");
        connect_signal(about_btn, "clicked", on_about_btn_clicked as *const c_void, std::ptr::null_mut());
        (g.gtk_box_pack_end)(header, about_btn, 0, 0, 0);

        let settings_btn = (g.gtk_button_new_with_label)(cstr("⚙").as_ptr());
        (g.gtk_widget_set_tooltip_text)(settings_btn, cstr("Settings").as_ptr());
        (g.gtk_widget_set_can_focus)(settings_btn, 0);
        add_class(settings_btn, "rusty-clipper-header-btn");
        connect_signal(settings_btn, "clicked", on_settings_btn_clicked as *const c_void, std::ptr::null_mut());
        (g.gtk_box_pack_end)(header, settings_btn, 0, 0, 0);

        let clear_btn = (g.gtk_button_new_with_label)(cstr("Clear all").as_ptr());
        (g.gtk_widget_set_tooltip_text)(clear_btn, cstr("Clear all unpinned items").as_ptr());
        (g.gtk_widget_set_can_focus)(clear_btn, 0);
        add_class(clear_btn, "rusty-clipper-clear-btn");
        connect_signal(clear_btn, "clicked", on_clear_clicked as *const c_void, std::ptr::null_mut());
        (g.gtk_box_pack_end)(header, clear_btn, 0, 0, 0);
        (g.gtk_box_pack_start)(root, header, 0, 0, 0);

        let paused_banner = (g.gtk_label_new)(cstr("⏸ Clipboard recording is paused").as_ptr());
        (g.gtk_widget_set_name)(paused_banner, cstr("rusty-clipper-paused-banner").as_ptr());
        (g.gtk_widget_set_no_show_all)(paused_banner, 1);
        (g.gtk_box_pack_start)(root, paused_banner, 0, 0, 0);

        let search_box = (g.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 0);
        (g.gtk_widget_set_name)(search_box, cstr("rusty-clipper-search-box").as_ptr());
        (g.gtk_widget_set_no_show_all)(search_box, 1);
        let search_entry = (g.gtk_search_entry_new)();
        (g.gtk_widget_set_name)(search_entry, cstr("rusty-clipper-search").as_ptr());
        (g.gtk_entry_set_placeholder_text)(search_entry, cstr("Search clipboard history…").as_ptr());
        connect_signal(search_entry, "changed", on_search_changed as *const c_void, std::ptr::null_mut());
        connect_signal(search_entry, "activate", on_search_activate as *const c_void, std::ptr::null_mut());
        (g.gtk_box_pack_start)(search_box, search_entry, 1, 1, 0);
        (g.gtk_box_pack_start)(root, search_box, 0, 0, 0);

        let scroll = (g.gtk_scrolled_window_new)(std::ptr::null_mut(), std::ptr::null_mut());
        (g.gtk_widget_set_name)(scroll, cstr("rusty-clipper-scroll").as_ptr());
        (g.gtk_scrolled_window_set_policy)(scroll, GTK_POLICY_NEVER, GTK_POLICY_AUTOMATIC);
        let listbox = (g.gtk_list_box_new)();
        (g.gtk_widget_set_name)(listbox, cstr("rusty-clipper-list").as_ptr());
        (g.gtk_list_box_set_selection_mode)(listbox, GTK_SELECTION_SINGLE);
        (g.gtk_list_box_set_activate_on_single_click)(listbox, 0);
        connect_signal(listbox, "button-release-event", on_list_button_release as *const c_void, std::ptr::null_mut());
        (g.gtk_container_add)(scroll, listbox);

        let empty_label = (g.gtk_label_new)(cstr("").as_ptr());
        (g.gtk_widget_set_name)(empty_label, cstr("rusty-clipper-empty").as_ptr());
        (g.gtk_label_set_line_wrap)(empty_label, 1);
        (g.gtk_widget_set_no_show_all)(empty_label, 1);

        let stack = (g.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 0);
        (g.gtk_box_pack_start)(stack, scroll, 1, 1, 0);
        (g.gtk_box_pack_start)(stack, empty_label, 1, 1, 0);
        (g.gtk_box_pack_start)(root, stack, 1, 1, 0);

        let footer = (g.gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 6);
        (g.gtk_widget_set_name)(footer, cstr("rusty-clipper-footer").as_ptr());
        let hint = (g.gtk_label_new)(cstr("Enter: paste  •  Ctrl+Enter: copy  •  Alt+P: pin  •  Del: remove").as_ptr());
        (g.gtk_widget_set_name)(hint, cstr("rusty-clipper-footer-hint").as_ptr());
        (g.gtk_label_set_xalign)(hint, 0.0);
        (g.gtk_box_pack_start)(footer, hint, 1, 1, 0);
        let count_label = (g.gtk_label_new)(cstr("").as_ptr());
        (g.gtk_widget_set_name)(count_label, cstr("rusty-clipper-footer-hint").as_ptr());
        (g.gtk_box_pack_end)(footer, count_label, 0, 0, 0);
        (g.gtk_box_pack_end)(root, footer, 0, 0, 0);

        let menu = (g.gtk_menu_new)();
        let open_mi = (g.gtk_menu_item_new_with_label)(cstr("Open Clipboard History (Win+V)").as_ptr());
        connect_signal(open_mi, "activate", on_menu_open as *const c_void, std::ptr::null_mut());
        (g.gtk_menu_shell_append)(menu, open_mi);
        (g.gtk_menu_shell_append)(menu, (g.gtk_separator_menu_item_new)());

        let pause_mi = (g.gtk_check_menu_item_new_with_label)(cstr("Pause recording").as_ptr());
        (g.gtk_check_menu_item_set_active)(pause_mi, config.paused as c_int);
        connect_signal(pause_mi, "toggled", on_menu_pause as *const c_void, std::ptr::null_mut());
        (g.gtk_menu_shell_append)(menu, pause_mi);

        let clear_mi = (g.gtk_menu_item_new_with_label)(cstr("Clear unpinned history").as_ptr());
        connect_signal(clear_mi, "activate", on_menu_clear as *const c_void, std::ptr::null_mut());
        (g.gtk_menu_shell_append)(menu, clear_mi);
        (g.gtk_menu_shell_append)(menu, (g.gtk_separator_menu_item_new)());

        let settings_mi = (g.gtk_menu_item_new_with_label)(cstr("Settings…").as_ptr());
        connect_signal(settings_mi, "activate", on_menu_settings as *const c_void, std::ptr::null_mut());
        (g.gtk_menu_shell_append)(menu, settings_mi);

        let about_mi = (g.gtk_menu_item_new_with_label)(cstr("About…").as_ptr());
        connect_signal(about_mi, "activate", on_menu_about as *const c_void, std::ptr::null_mut());
        (g.gtk_menu_shell_append)(menu, about_mi);

        let quit_mi = (g.gtk_menu_item_new_with_label)(cstr("Quit").as_ptr());
        connect_signal(quit_mi, "activate", on_menu_quit as *const c_void, std::ptr::null_mut());
        (g.gtk_menu_shell_append)(menu, quit_mi);
        (g.gtk_widget_show_all)(menu);

        let mut tray_icon: *mut c_void = std::ptr::null_mut();
        if let Some(new_icon) = g.xapp_status_icon_new {
            tray_icon = new_icon();
            if let Some(f) = g.xapp_status_icon_set_name { f(tray_icon, cstr("rusty-clipper").as_ptr()); }
            if let Some(f) = g.xapp_status_icon_set_icon_name { f(tray_icon, cstr(icon_path()).as_ptr()); }
            if let Some(f) = g.xapp_status_icon_set_secondary_menu { f(tray_icon, menu); }
            connect_signal(tray_icon, "activate", on_tray_activate as *const c_void, std::ptr::null_mut());
        }

        let hk = config.hotkey.clone();
        APP = Box::into_raw(Box::new(AppState {
            config,
            store,
            x11,
            clipboard,
            popup,
            css_provider,
            paused_banner,
            search_box,
            search_entry,
            scroll,
            listbox,
            empty_label,
            count_label,
            tray_icon,
            pause_menu_item: pause_mi,
            settings_dialog: std::ptr::null_mut(),
            search_visible: false,
            suppress_focus_out: false,
            suppress_list_release: false,
            last_written_digest: None,
            last_active_window: 0,
            bound_hotkey: None,
            displayed_items: Vec::new(),
            row_widgets: Vec::new(),
            capture_timer_id: 0,
        }));

        apply_theme();
        sync_tray();
        bind_hotkey(&hk);
        ensure_desktop_keybinding(&hk, &exec_path(), &format!("{APP_NAME} Clipboard History"));

        connect_signal(popup, "key-press-event", on_key_press as *const c_void, std::ptr::null_mut());
        connect_signal(popup, "focus-out-event", on_focus_out as *const c_void, std::ptr::null_mut());
        connect_signal(popup, "delete-event", on_delete_event as *const c_void, std::ptr::null_mut());
        connect_signal(clipboard, "owner-change", on_clipboard_owner_change as *const c_void, std::ptr::null_mut());

        start_ipc_server();

        app().store.prune_expired(app().config.ttl_minutes);
        (g.g_timeout_add)(30_000, on_ttl_tick, std::ptr::null_mut());

        if app().store.stats().0 == 0 {
            (g.g_idle_add)(idle_capture_clipboard, std::ptr::null_mut());
        }
        match start_mode {
            "show" => { (g.g_idle_add)(idle_show_popup, std::ptr::null_mut()); }
            "settings" => { (g.g_idle_add)(idle_open_settings, std::ptr::null_mut()); }
            "about" => { (g.g_idle_add)(idle_open_about, std::ptr::null_mut()); }
            _ => {}
        }

        (g.gtk_main)();
    }
}
