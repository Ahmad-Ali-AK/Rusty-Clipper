//! Compact 2-tab Settings & About dialog (General + About).

use std::ffi::{c_int, c_void, CStr};

use crate::ffi::{
    add_class, connect_signal, cstr, gtk, GTK_ALIGN_CENTER, GTK_DIALOG_DESTROY_WITH_PARENT,
    GTK_JUSTIFY_CENTER, GTK_ORIENTATION_HORIZONTAL, GTK_ORIENTATION_VERTICAL,
    GTK_RESPONSE_CANCEL, GTK_RESPONSE_OK, GTK_WIN_POS_CENTER,
};
use crate::hotkey::{register_desktop_keybinding, DesktopEnv};
use crate::{APP_NAME, AUTHOR, DEDICATION, GITHUB_URL, VERSION};

pub struct DialogWidgets {
    pub hotkey_entry: *mut c_void,
    pub theme_combo: *mut c_void,
    pub max_spin: *mut c_void,
    pub ttl_spin: *mut c_void,
    pub auto_paste_chk: *mut c_void,
    pub term_paste_chk: *mut c_void,
    pub cursor_chk: *mut c_void,
    pub tray_chk: *mut c_void,
    pub status_lbl: *mut c_void,
}

unsafe extern "C" fn on_bind_system(_btn: *mut c_void, data: *mut c_void) {
    let w = &*(data as *const DialogWidgets);
    let raw = (gtk().gtk_entry_get_text)(w.hotkey_entry);
    let binding = if raw.is_null() {
        "<Super>v".to_string()
    } else {
        CStr::from_ptr(raw).to_string_lossy().trim().to_string()
    };
    let binding = if binding.is_empty() { "<Super>v" } else { &binding };
    let exec_cmd = format!("{} --toggle", crate::exec_path());
    let (ok, de_name) = register_desktop_keybinding(binding, &exec_cmd, &format!("{APP_NAME} Clipboard History"));
    let msg = if ok {
        format!("Registered {binding} in {de_name} keyboard settings.")
    } else {
        format!("Could not update {de_name} keyboard settings; using X11 hotkey.")
    };
    (gtk().gtk_label_set_text)(w.status_lbl, cstr(&msg).as_ptr());
}

unsafe extern "C" fn on_dialog_response(dialog: *mut c_void, response_id: c_int, data: *mut c_void) {
    let w = Box::from_raw(data as *mut DialogWidgets);
    if response_id == GTK_RESPONSE_OK {
        crate::apply_settings_from_dialog(&w);
    }
    (gtk().gtk_widget_destroy)(dialog);
    crate::clear_settings_dialog();
}

pub unsafe fn show_settings_dialog(initial_tab: c_int) -> *mut c_void {
    let g = gtk();
    let dialog = (g.gtk_dialog_new_with_buttons)(
        cstr(&format!("{APP_NAME} Settings")).as_ptr(),
        std::ptr::null_mut(),
        GTK_DIALOG_DESTROY_WITH_PARENT,
        cstr("Cancel").as_ptr(),
        GTK_RESPONSE_CANCEL,
        cstr("Save").as_ptr(),
        GTK_RESPONSE_OK,
        std::ptr::null(),
    );
    (g.gtk_window_set_default_size)(dialog, 420, -1);
    (g.gtk_window_set_resizable)(dialog, 0);
    (g.gtk_window_set_position)(dialog, GTK_WIN_POS_CENTER);

    let area = (g.gtk_dialog_get_content_area)(dialog);
    (g.gtk_box_set_spacing)(area, 8);
    (g.gtk_container_set_border_width)(area, 10);

    let notebook = (g.gtk_notebook_new)();
    (g.gtk_container_add)(area, notebook);

    let grid = (g.gtk_grid_new)();
    (g.gtk_grid_set_column_spacing)(grid, 12);
    (g.gtk_grid_set_row_spacing)(grid, 10);
    (g.gtk_container_set_border_width)(grid, 12);
    (g.gtk_notebook_append_page)(notebook, grid, (g.gtk_label_new)(cstr("General").as_ptr()));

    let cfg = crate::app_config();
    let mut row = 0;

    let l = (g.gtk_label_new)(cstr("Open history shortcut:").as_ptr());
    (g.gtk_label_set_xalign)(l, 0.0);
    let hotkey_entry = (g.gtk_entry_new)();
    (g.gtk_entry_set_text)(hotkey_entry, cstr(&cfg.hotkey).as_ptr());
    (g.gtk_widget_set_tooltip_text)(hotkey_entry, cstr("GTK accelerator format, e.g. <Super>v").as_ptr());
    (g.gtk_grid_attach)(grid, l, 0, row, 1, 1);
    (g.gtk_grid_attach)(grid, hotkey_entry, 1, row, 1, 1);
    row += 1;

    let l = (g.gtk_label_new)(cstr("Theme:").as_ptr());
    (g.gtk_label_set_xalign)(l, 0.0);
    let theme_combo = (g.gtk_combo_box_text_new)();
    (g.gtk_combo_box_text_append)(theme_combo, cstr("dark").as_ptr(), cstr("Dark (Windows 10)").as_ptr());
    (g.gtk_combo_box_text_append)(theme_combo, cstr("light").as_ptr(), cstr("Light (Windows 10)").as_ptr());
    (g.gtk_combo_box_set_active_id)(theme_combo, cstr(&cfg.theme).as_ptr());
    (g.gtk_grid_attach)(grid, l, 0, row, 1, 1);
    (g.gtk_grid_attach)(grid, theme_combo, 1, row, 1, 1);
    row += 1;

    let l = (g.gtk_label_new)(cstr("Max history items:").as_ptr());
    (g.gtk_label_set_xalign)(l, 0.0);
    let max_spin = (g.gtk_spin_button_new_with_range)(10.0, 500.0, 10.0);
    (g.gtk_spin_button_set_value)(max_spin, cfg.max_items as f64);
    (g.gtk_grid_attach)(grid, l, 0, row, 1, 1);
    (g.gtk_grid_attach)(grid, max_spin, 1, row, 1, 1);
    row += 1;

    let l = (g.gtk_label_new)(cstr("Time to live (minutes):").as_ptr());
    (g.gtk_label_set_xalign)(l, 0.0);
    let ttl_spin = (g.gtk_spin_button_new_with_range)(0.0, 525_600.0, 1.0);
    (g.gtk_spin_button_set_value)(ttl_spin, cfg.ttl_minutes as f64);
    (g.gtk_widget_set_tooltip_text)(
        ttl_spin,
        cstr("0 = Infinite (never expire). Minimum 1 minute. Pinned items never expire.").as_ptr(),
    );
    (g.gtk_grid_attach)(grid, l, 0, row, 1, 1);
    (g.gtk_grid_attach)(grid, ttl_spin, 1, row, 1, 1);
    row += 1;

    let auto_paste_chk = (g.gtk_check_button_new_with_label)(cstr("Auto-paste when selecting an item").as_ptr());
    (g.gtk_toggle_button_set_active)(auto_paste_chk, cfg.auto_paste as c_int);
    (g.gtk_grid_attach)(grid, auto_paste_chk, 0, row, 2, 1);
    row += 1;

    let term_paste_chk = (g.gtk_check_button_new_with_label)(cstr("Use Ctrl+Shift+V inside terminal windows").as_ptr());
    (g.gtk_toggle_button_set_active)(term_paste_chk, cfg.terminal_shift_paste as c_int);
    (g.gtk_grid_attach)(grid, term_paste_chk, 0, row, 2, 1);
    row += 1;

    let cursor_chk = (g.gtk_check_button_new_with_label)(cstr("Open popup near mouse cursor").as_ptr());
    (g.gtk_toggle_button_set_active)(cursor_chk, cfg.open_at_cursor as c_int);
    (g.gtk_grid_attach)(grid, cursor_chk, 0, row, 2, 1);
    row += 1;

    let tray_chk = (g.gtk_check_button_new_with_label)(cstr("Show tray icon").as_ptr());
    (g.gtk_toggle_button_set_active)(tray_chk, cfg.show_tray as c_int);
    (g.gtk_grid_attach)(grid, tray_chk, 0, row, 2, 1);
    row += 1;

    let de_name = DesktopEnv::detect().display_name();
    let cinn_btn = (g.gtk_button_new_with_label)(
        cstr(&format!("Bind shortcut in {de_name} Settings")).as_ptr(),
    );
    (g.gtk_widget_set_tooltip_text)(
        cinn_btn,
        cstr("Registers the shortcut in your Linux desktop environment (GNOME, Cinnamon, XFCE, MATE, KDE)").as_ptr(),
    );
    (g.gtk_grid_attach)(grid, cinn_btn, 0, row, 2, 1);
    row += 1;

    let status_lbl = (g.gtk_label_new)(cstr(&format!("{APP_NAME} v{VERSION} (Rust)")).as_ptr());
    (g.gtk_label_set_xalign)(status_lbl, 0.0);
    (g.gtk_widget_set_opacity)(status_lbl, 0.65);
    (g.gtk_grid_attach)(grid, status_lbl, 0, row, 2, 1);

    // --- About tab ---
    let about_box = (g.gtk_box_new)(GTK_ORIENTATION_VERTICAL, 10);
    (g.gtk_container_set_border_width)(about_box, 20);
    (g.gtk_widget_set_halign)(about_box, GTK_ALIGN_CENTER);
    (g.gtk_widget_set_valign)(about_box, GTK_ALIGN_CENTER);

    let title_lbl = (g.gtk_label_new)(std::ptr::null());
    (g.gtk_label_set_markup)(title_lbl, cstr(&format!("<span size='x-large' weight='bold'>{APP_NAME}</span>")).as_ptr());
    (g.gtk_box_pack_start)(about_box, title_lbl, 0, 0, 0);

    let ver_lbl = (g.gtk_label_new)(cstr(&format!("Version {VERSION} • Native Rust Edition")).as_ptr());
    (g.gtk_widget_set_opacity)(ver_lbl, 0.75);
    (g.gtk_box_pack_start)(about_box, ver_lbl, 0, 0, 0);

    let desc_lbl = (g.gtk_label_new)(cstr("Fast, lightweight Windows 10 style clipboard\nmanager with history for Linux.").as_ptr());
    (g.gtk_label_set_justify)(desc_lbl, GTK_JUSTIFY_CENTER);
    (g.gtk_box_pack_start)(about_box, desc_lbl, 0, 0, 4);

    let how_lbl = (g.gtk_label_new)(std::ptr::null());
    (g.gtk_label_set_markup)(
        how_lbl,
        cstr(
            "<b>How it works</b>\n\
             • Captures copied text and images into local SQLite storage\n\
             • Press <b>Win+V</b> (Super+V) to open history near your cursor\n\
             • Click or press <b>Enter</b> to paste, <b>Alt+P</b> / ● to pin, <b>Del</b> / ✕ to delete\n\
             • Unpinned items auto-expire when a TTL is set in General",
        )
        .as_ptr(),
    );
    (g.gtk_label_set_xalign)(how_lbl, 0.0);
    (g.gtk_box_pack_start)(about_box, how_lbl, 0, 0, 4);

    let author_lbl = (g.gtk_label_new)(std::ptr::null());
    (g.gtk_label_set_markup)(author_lbl, cstr(&format!("Created by <b>{AUTHOR}</b>")).as_ptr());
    (g.gtk_box_pack_start)(about_box, author_lbl, 0, 0, 2);

    let link_btn = (g.gtk_link_button_new_with_label)(cstr(GITHUB_URL).as_ptr(), cstr("GitHub: Ahmad-Ali-AK/Rusty-Clipper").as_ptr());
    (g.gtk_widget_set_halign)(link_btn, GTK_ALIGN_CENTER);
    (g.gtk_box_pack_start)(about_box, link_btn, 0, 0, 0);

    let sep = (g.gtk_separator_new)(GTK_ORIENTATION_HORIZONTAL);
    (g.gtk_box_pack_start)(about_box, sep, 0, 0, 6);

    let ded_lbl = (g.gtk_label_new)(std::ptr::null());
    (g.gtk_label_set_markup)(ded_lbl, cstr(&format!("<b>{DEDICATION}</b>")).as_ptr());
    (g.gtk_label_set_justify)(ded_lbl, GTK_JUSTIFY_CENTER);
    (g.gtk_box_pack_start)(about_box, ded_lbl, 0, 0, 2);

    (g.gtk_notebook_append_page)(notebook, about_box, (g.gtk_label_new)(cstr("About").as_ptr()));
    add_class(cinn_btn, "suggested-action");

    let widgets = Box::into_raw(Box::new(DialogWidgets {
        hotkey_entry,
        theme_combo,
        max_spin,
        ttl_spin,
        auto_paste_chk,
        term_paste_chk,
        cursor_chk,
        tray_chk,
        status_lbl,
    }));

    connect_signal(cinn_btn, "clicked", on_bind_system as *const c_void, widgets as *mut c_void);
    connect_signal(dialog, "response", on_dialog_response as *const c_void, widgets as *mut c_void);

    (g.gtk_widget_show_all)(dialog);
    if initial_tab == 0 || initial_tab == 1 {
        (g.gtk_notebook_set_current_page)(notebook, initial_tab);
    }
    dialog
}
