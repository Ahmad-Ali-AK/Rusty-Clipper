//! Minimal dynamic FFI bindings via `dlopen`/`dlsym` to Linux Mint system libraries.
//! Zero `-dev` headers and zero external Cargo crates required.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::{c_char, c_double, c_int, c_long, c_uchar, c_uint, c_ulong, c_void, CString};
use std::sync::OnceLock;

pub const RTLD_LAZY: c_int = 0x1;
pub const RTLD_GLOBAL: c_int = 0x100;

extern "C" {
    pub fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    pub fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

pub unsafe fn load_lib(names: &[&str]) -> *mut c_void {
    for name in names {
        if let Ok(cname) = CString::new(*name) {
            let h = dlopen(cname.as_ptr(), RTLD_LAZY | RTLD_GLOBAL);
            if !h.is_null() {
                return h;
            }
        }
    }
    std::ptr::null_mut()
}

pub unsafe fn load_sym<T: Copy>(handle: *mut c_void, name: &str) -> T {
    let cname = CString::new(name).unwrap();
    let p = dlsym(handle, cname.as_ptr());
    if p.is_null() {
        panic!("Missing symbol: {name}");
    }
    std::mem::transmute_copy::<*mut c_void, T>(&p)
}

pub unsafe fn try_load_sym<T: Copy>(handle: *mut c_void, name: &str) -> Option<T> {
    if handle.is_null() {
        return None;
    }
    let cname = CString::new(name).ok()?;
    let p = dlsym(handle, cname.as_ptr());
    if p.is_null() {
        return None;
    }
    Some(std::mem::transmute_copy::<*mut c_void, T>(&p))
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GdkRectangle {
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GdkEventKey {
    pub type_: c_int,
    pub window: *mut c_void,
    pub send_event: i8,
    pub time: u32,
    pub state: u32,
    pub keyval: u32,
    pub length: c_int,
    pub string: *mut c_char,
    pub hardware_keycode: u16,
    pub group: u8,
    pub is_modifier: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GdkEventButton {
    pub type_: c_int,
    pub window: *mut c_void,
    pub send_event: i8,
    pub time: u32,
    pub x: c_double,
    pub y: c_double,
    pub axes: *mut c_double,
    pub state: u32,
    pub button: u32,
    pub device: *mut c_void,
    pub x_root: c_double,
    pub y_root: c_double,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XClassHint {
    pub res_name: *mut c_char,
    pub res_class: *mut c_char,
}

#[repr(C)]
pub struct GList {
    pub data: *mut c_void,
    pub next: *mut GList,
    pub prev: *mut GList,
}

pub const GDK_CURRENT_TIME: u32 = 0;
pub const GDK_CONTROL_MASK: u32 = 1 << 2;
pub const GDK_MOD1_MASK: u32 = 1 << 3;

pub const GDK_KEY_ESCAPE: u32 = 0xff1b;
pub const GDK_KEY_RETURN: u32 = 0xff0d;
pub const GDK_KEY_KP_ENTER: u32 = 0xff8d;
pub const GDK_KEY_DELETE: u32 = 0xffff;
pub const GDK_KEY_UP: u32 = 0xff52;
pub const GDK_KEY_DOWN: u32 = 0xff54;
pub const GDK_KEY_F_LOWER: u32 = 0x0066;
pub const GDK_KEY_F_UPPER: u32 = 0x0046;
pub const GDK_KEY_P_LOWER: u32 = 0x0070;
pub const GDK_KEY_P_UPPER: u32 = 0x0050;

pub const GDK_WINDOW_TYPE_HINT_UTILITY: c_int = 5;
pub const GTK_WINDOW_TOPLEVEL: c_int = 0;
pub const GTK_WIN_POS_CENTER: c_int = 1;
pub const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
pub const GTK_ORIENTATION_VERTICAL: c_int = 1;
pub const GTK_SELECTION_SINGLE: c_int = 1;
pub const GTK_POLICY_AUTOMATIC: c_int = 1;
pub const GTK_POLICY_NEVER: c_int = 2;
pub const GTK_JUSTIFY_CENTER: c_int = 2;
pub const GTK_ALIGN_START: c_int = 1;
pub const GTK_ALIGN_CENTER: c_int = 3;
pub const PANGO_WRAP_WORD_CHAR: c_int = 2;
pub const PANGO_ELLIPSIZE_END: c_int = 3;
pub const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: u32 = 600;
pub const GTK_RESPONSE_OK: c_int = -5;
pub const GTK_RESPONSE_CANCEL: c_int = -6;
pub const GTK_DIALOG_DESTROY_WITH_PARENT: c_int = 2;

pub const SQLITE_OK: c_int = 0;
pub const SQLITE_ROW: c_int = 100;
pub const SQLITE_DONE: c_int = 101;
pub const SQLITE_TRANSIENT: isize = -1;

pub struct SqliteApi {
    pub open: unsafe extern "C" fn(*const c_char, *mut *mut c_void) -> c_int,
    pub close: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub exec: unsafe extern "C" fn(*mut c_void, *const c_char, *mut c_void, *mut c_void, *mut *mut c_char) -> c_int,
    pub free: unsafe extern "C" fn(*mut c_void),
    pub prepare_v2: unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int,
    pub step: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub finalize: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub bind_text: unsafe extern "C" fn(*mut c_void, c_int, *const c_char, c_int, isize) -> c_int,
    pub bind_int64: unsafe extern "C" fn(*mut c_void, c_int, i64) -> c_int,
    pub bind_double: unsafe extern "C" fn(*mut c_void, c_int, c_double) -> c_int,
    pub column_int64: unsafe extern "C" fn(*mut c_void, c_int) -> i64,
    pub column_double: unsafe extern "C" fn(*mut c_void, c_int) -> c_double,
    pub column_text: unsafe extern "C" fn(*mut c_void, c_int) -> *const c_uchar,
    pub last_insert_rowid: unsafe extern "C" fn(*mut c_void) -> i64,
    pub changes: unsafe extern "C" fn(*mut c_void) -> c_int,
}

static SQLITE: OnceLock<SqliteApi> = OnceLock::new();

pub fn sqlite() -> &'static SqliteApi {
    SQLITE.get_or_init(|| unsafe {
        let h = load_lib(&["libsqlite3.so.0", "libsqlite3.so"]);
        assert!(!h.is_null(), "libsqlite3.so.0 not found");
        SqliteApi {
            open: load_sym(h, "sqlite3_open"),
            close: load_sym(h, "sqlite3_close"),
            exec: load_sym(h, "sqlite3_exec"),
            free: load_sym(h, "sqlite3_free"),
            prepare_v2: load_sym(h, "sqlite3_prepare_v2"),
            step: load_sym(h, "sqlite3_step"),
            finalize: load_sym(h, "sqlite3_finalize"),
            bind_text: load_sym(h, "sqlite3_bind_text"),
            bind_int64: load_sym(h, "sqlite3_bind_int64"),
            bind_double: load_sym(h, "sqlite3_bind_double"),
            column_int64: load_sym(h, "sqlite3_column_int64"),
            column_double: load_sym(h, "sqlite3_column_double"),
            column_text: load_sym(h, "sqlite3_column_text"),
            last_insert_rowid: load_sym(h, "sqlite3_last_insert_rowid"),
            changes: load_sym(h, "sqlite3_changes"),
        }
    })
}

pub struct X11Api {
    pub open_display: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    pub close_display: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub flush: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub sync: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    pub default_root_window: unsafe extern "C" fn(*mut c_void) -> c_ulong,
    pub intern_atom: unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_ulong,
    pub get_window_property: unsafe extern "C" fn(
        *mut c_void, c_ulong, c_ulong, c_long, c_long, c_int, c_ulong,
        *mut c_ulong, *mut c_int, *mut c_ulong, *mut c_ulong, *mut *mut c_void,
    ) -> c_int,
    pub x_free: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub get_input_focus: unsafe extern "C" fn(*mut c_void, *mut c_ulong, *mut c_int) -> c_int,
    pub set_input_focus: unsafe extern "C" fn(*mut c_void, c_ulong, c_int, c_ulong) -> c_int,
    pub get_class_hint: unsafe extern "C" fn(*mut c_void, c_ulong, *mut XClassHint) -> c_int,
    pub keysym_to_keycode: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_uchar,
    pub query_keymap: unsafe extern "C" fn(*mut c_void, *mut c_char) -> c_int,
    pub fake_key_event: unsafe extern "C" fn(*mut c_void, c_uint, c_int, c_ulong) -> c_int,
}

static X11: OnceLock<Option<X11Api>> = OnceLock::new();

pub fn x11() -> Option<&'static X11Api> {
    X11.get_or_init(|| unsafe {
        let hx = load_lib(&["libX11.so.6", "libX11.so"]);
        let ht = load_lib(&["libXtst.so.6", "libXtst.so"]);
        if hx.is_null() || ht.is_null() {
            return None;
        }
        Some(X11Api {
            open_display: load_sym(hx, "XOpenDisplay"),
            close_display: load_sym(hx, "XCloseDisplay"),
            flush: load_sym(hx, "XFlush"),
            sync: load_sym(hx, "XSync"),
            default_root_window: load_sym(hx, "XDefaultRootWindow"),
            intern_atom: load_sym(hx, "XInternAtom"),
            get_window_property: load_sym(hx, "XGetWindowProperty"),
            x_free: load_sym(hx, "XFree"),
            get_input_focus: load_sym(hx, "XGetInputFocus"),
            set_input_focus: load_sym(hx, "XSetInputFocus"),
            get_class_hint: load_sym(hx, "XGetClassHint"),
            keysym_to_keycode: load_sym(hx, "XKeysymToKeycode"),
            query_keymap: load_sym(hx, "XQueryKeymap"),
            fake_key_event: load_sym(ht, "XTestFakeKeyEvent"),
        })
    })
    .as_ref()
}

pub struct GtkApi {
    pub g_free: unsafe extern "C" fn(*mut c_void),
    pub g_object_unref: unsafe extern "C" fn(*mut c_void),
    pub g_idle_add: unsafe extern "C" fn(extern "C" fn(*mut c_void) -> c_int, *mut c_void) -> c_uint,
    pub g_timeout_add: unsafe extern "C" fn(c_uint, extern "C" fn(*mut c_void) -> c_int, *mut c_void) -> c_uint,
    pub g_source_remove: unsafe extern "C" fn(c_uint) -> c_int,
    pub g_signal_connect_data: unsafe extern "C" fn(
        *mut c_void, *const c_char, *const c_void, *mut c_void, *const c_void, c_int,
    ) -> c_ulong,
    pub g_list_free: unsafe extern "C" fn(*mut GList),

    pub gdk_atom_intern: unsafe extern "C" fn(*const c_char, c_int) -> *mut c_void,
    pub gdk_display_get_default: unsafe extern "C" fn() -> *mut c_void,
    pub gdk_display_get_default_seat: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gdk_seat_get_pointer: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gdk_device_get_position: unsafe extern "C" fn(*mut c_void, *mut *mut c_void, *mut c_int, *mut c_int),
    pub gdk_display_get_monitor_at_point: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> *mut c_void,
    pub gdk_display_get_primary_monitor: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gdk_monitor_get_workarea: unsafe extern "C" fn(*mut c_void, *mut GdkRectangle),
    pub gdk_screen_get_rgba_visual: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gdk_screen_is_composited: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub gdk_keyval_to_unicode: unsafe extern "C" fn(u32) -> u32,
    pub gdk_window_raise: unsafe extern "C" fn(*mut c_void),
    pub gdk_window_focus: unsafe extern "C" fn(*mut c_void, u32),
    pub gdk_window_set_skip_taskbar_hint: unsafe extern "C" fn(*mut c_void, c_int),
    pub gdk_window_set_skip_pager_hint: unsafe extern "C" fn(*mut c_void, c_int),

    pub gtk_init: unsafe extern "C" fn(*mut c_int, *mut *mut *mut c_char),
    pub gtk_main: unsafe extern "C" fn(),
    pub gtk_main_quit: unsafe extern "C" fn(),

    pub gtk_clipboard_get: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gtk_clipboard_wait_for_text: unsafe extern "C" fn(*mut c_void) -> *mut c_char,
    pub gtk_clipboard_set_text: unsafe extern "C" fn(*mut c_void, *const c_char, c_int),
    pub gtk_clipboard_wait_for_image: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    pub gtk_clipboard_set_image: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    pub gtk_clipboard_store: unsafe extern "C" fn(*mut c_void),

    pub gtk_image_new_from_pixbuf: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,

    pub gdk_pixbuf_get_width: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    pub gdk_pixbuf_get_height: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    pub gdk_pixbuf_get_pixels: Option<unsafe extern "C" fn(*mut c_void) -> *const c_uchar>,
    pub gdk_pixbuf_get_byte_length: Option<unsafe extern "C" fn(*mut c_void) -> usize>,
    pub gdk_pixbuf_scale_simple: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int) -> *mut c_void>,
    pub gdk_pixbuf_new_from_file: Option<unsafe extern "C" fn(*const c_char, *mut *mut c_void) -> *mut c_void>,
    pub gdk_pixbuf_save: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, *mut *mut c_void, ...) -> c_int>,

    pub gtk_css_provider_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_css_provider_load_from_data: unsafe extern "C" fn(*mut c_void, *const c_char, isize, *mut *mut c_void) -> c_int,
    pub gtk_style_context_add_provider_for_screen: unsafe extern "C" fn(*mut c_void, *mut c_void, u32),
    pub gtk_widget_get_style_context: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gtk_style_context_add_class: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_style_context_remove_class: unsafe extern "C" fn(*mut c_void, *const c_char),

    pub gtk_window_new: unsafe extern "C" fn(c_int) -> *mut c_void,
    pub gtk_window_set_title: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_window_set_decorated: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_resizable: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_skip_taskbar_hint: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_skip_pager_hint: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_keep_above: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_accept_focus: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_focus_on_map: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_type_hint: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_set_default_size: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    pub gtk_window_set_position: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_window_stick: unsafe extern "C" fn(*mut c_void),
    pub gtk_window_move: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    pub gtk_window_present: unsafe extern "C" fn(*mut c_void),
    pub gtk_window_present_with_time: unsafe extern "C" fn(*mut c_void, u32),
    pub gtk_window_is_active: unsafe extern "C" fn(*mut c_void) -> c_int,

    pub gtk_widget_set_name: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_widget_set_size_request: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    pub gtk_widget_set_app_paintable: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_widget_get_screen: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gtk_widget_set_visual: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub gtk_widget_get_window: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gtk_widget_show: unsafe extern "C" fn(*mut c_void),
    pub gtk_widget_show_all: unsafe extern "C" fn(*mut c_void),
    pub gtk_widget_hide: unsafe extern "C" fn(*mut c_void),
    pub gtk_widget_get_visible: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub gtk_widget_set_no_show_all: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_widget_set_can_focus: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_widget_grab_focus: unsafe extern "C" fn(*mut c_void),
    pub gtk_widget_has_focus: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub gtk_widget_set_tooltip_text: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_widget_set_halign: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_widget_set_valign: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_widget_set_hexpand: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_widget_set_opacity: unsafe extern "C" fn(*mut c_void, c_double),
    pub gtk_widget_destroy: unsafe extern "C" fn(*mut c_void),
    pub gtk_widget_get_allocation: unsafe extern "C" fn(*mut c_void, *mut GdkRectangle),

    pub gtk_container_add: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub gtk_container_remove: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub gtk_container_get_children: unsafe extern "C" fn(*mut c_void) -> *mut GList,
    pub gtk_container_set_border_width: unsafe extern "C" fn(*mut c_void, c_uint),

    pub gtk_box_new: unsafe extern "C" fn(c_int, c_int) -> *mut c_void,
    pub gtk_box_pack_start: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, c_int, c_uint),
    pub gtk_box_pack_end: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, c_int, c_uint),
    pub gtk_box_set_spacing: unsafe extern "C" fn(*mut c_void, c_int),

    pub gtk_grid_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_grid_set_column_spacing: unsafe extern "C" fn(*mut c_void, c_uint),
    pub gtk_grid_set_row_spacing: unsafe extern "C" fn(*mut c_void, c_uint),
    pub gtk_grid_attach: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, c_int, c_int, c_int),

    pub gtk_notebook_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_notebook_append_page: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> c_int,
    pub gtk_notebook_set_current_page: unsafe extern "C" fn(*mut c_void, c_int),

    pub gtk_label_new: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    pub gtk_label_set_text: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_label_set_markup: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_label_set_xalign: unsafe extern "C" fn(*mut c_void, f32),
    pub gtk_label_set_yalign: unsafe extern "C" fn(*mut c_void, f32),
    pub gtk_label_set_line_wrap: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_label_set_line_wrap_mode: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_label_set_lines: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_label_set_max_width_chars: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_label_set_ellipsize: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_label_set_justify: unsafe extern "C" fn(*mut c_void, c_int),

    pub gtk_button_new_with_label: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    pub gtk_link_button_new_with_label: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_void,
    pub gtk_separator_new: unsafe extern "C" fn(c_int) -> *mut c_void,

    pub gtk_search_entry_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_entry_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_entry_set_text: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_entry_get_text: unsafe extern "C" fn(*mut c_void) -> *const c_char,
    pub gtk_entry_set_placeholder_text: unsafe extern "C" fn(*mut c_void, *const c_char),
    pub gtk_editable_set_position: unsafe extern "C" fn(*mut c_void, c_int),

    pub gtk_check_button_new_with_label: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    pub gtk_toggle_button_set_active: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_toggle_button_get_active: unsafe extern "C" fn(*mut c_void) -> c_int,

    pub gtk_combo_box_text_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_combo_box_text_append: unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char),
    pub gtk_combo_box_set_active_id: unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int,
    pub gtk_combo_box_get_active_id: unsafe extern "C" fn(*mut c_void) -> *const c_char,

    pub gtk_spin_button_new_with_range: unsafe extern "C" fn(c_double, c_double, c_double) -> *mut c_void,
    pub gtk_spin_button_set_value: unsafe extern "C" fn(*mut c_void, c_double),
    pub gtk_spin_button_get_value_as_int: unsafe extern "C" fn(*mut c_void) -> c_int,

    pub gtk_scrolled_window_new: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void,
    pub gtk_scrolled_window_set_policy: unsafe extern "C" fn(*mut c_void, c_int, c_int),
    pub gtk_scrolled_window_get_vadjustment: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gtk_adjustment_get_value: unsafe extern "C" fn(*mut c_void) -> c_double,
    pub gtk_adjustment_set_value: unsafe extern "C" fn(*mut c_void, c_double),
    pub gtk_adjustment_get_page_size: unsafe extern "C" fn(*mut c_void) -> c_double,

    pub gtk_list_box_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_list_box_set_selection_mode: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_list_box_set_activate_on_single_click: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_list_box_select_row: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub gtk_list_box_get_selected_row: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub gtk_list_box_get_row_at_index: unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void,
    pub gtk_list_box_get_row_at_y: unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void,
    pub gtk_list_box_row_new: unsafe extern "C" fn() -> *mut c_void,

    pub gtk_dialog_new_with_buttons: unsafe extern "C" fn(*const c_char, *mut c_void, c_int, *const c_char, c_int, *const c_char, c_int, *const c_void) -> *mut c_void,
    pub gtk_dialog_get_content_area: unsafe extern "C" fn(*mut c_void) -> *mut c_void,

    pub gtk_menu_new: unsafe extern "C" fn() -> *mut c_void,
    pub gtk_menu_shell_append: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub gtk_menu_item_new_with_label: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    pub gtk_check_menu_item_new_with_label: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    pub gtk_check_menu_item_set_active: unsafe extern "C" fn(*mut c_void, c_int),
    pub gtk_check_menu_item_get_active: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub gtk_separator_menu_item_new: unsafe extern "C" fn() -> *mut c_void,

    pub keybinder_init: Option<unsafe extern "C" fn()>,
    pub keybinder_bind: Option<unsafe extern "C" fn(*const c_char, extern "C" fn(*const c_char, *mut c_void), *mut c_void) -> c_int>,
    pub keybinder_unbind: Option<unsafe extern "C" fn(*const c_char, extern "C" fn(*const c_char, *mut c_void))>,

    pub xapp_status_icon_new: Option<unsafe extern "C" fn() -> *mut c_void>,
    pub xapp_status_icon_set_name: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    pub xapp_status_icon_set_icon_name: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    pub xapp_status_icon_set_tooltip_text: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    pub xapp_status_icon_set_secondary_menu: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    pub xapp_status_icon_set_visible: Option<unsafe extern "C" fn(*mut c_void, c_int)>,
}

static GTK: OnceLock<GtkApi> = OnceLock::new();

pub fn gtk() -> &'static GtkApi {
    GTK.get_or_init(|| unsafe {
        let hg = load_lib(&["libglib-2.0.so.0", "libglib-2.0.so"]);
        let ho = load_lib(&["libgobject-2.0.so.0", "libgobject-2.0.so"]);
        let hd = load_lib(&["libgdk-3.so.0", "libgdk-3.so"]);
        let hpb = load_lib(&["libgdk_pixbuf-2.0.so.0", "libgdk_pixbuf-2.0.so"]);
        let hk = load_lib(&["libgtk-3.so.0", "libgtk-3.so"]);
        let hkb = load_lib(&["libkeybinder-3.0.so.0", "libkeybinder-3.0.so"]);
        let hxa = load_lib(&["libxapp.so.1", "libxapp.so"]);
        assert!(!hg.is_null() && !ho.is_null() && !hd.is_null() && !hk.is_null(), "GTK3 libraries not found");

        GtkApi {
            g_free: load_sym(hg, "g_free"),
            g_object_unref: load_sym(ho, "g_object_unref"),
            g_idle_add: load_sym(hg, "g_idle_add"),
            g_timeout_add: load_sym(hg, "g_timeout_add"),
            g_source_remove: load_sym(hg, "g_source_remove"),
            g_signal_connect_data: load_sym(ho, "g_signal_connect_data"),
            g_list_free: load_sym(hg, "g_list_free"),

            gdk_atom_intern: load_sym(hd, "gdk_atom_intern"),
            gdk_display_get_default: load_sym(hd, "gdk_display_get_default"),
            gdk_display_get_default_seat: load_sym(hd, "gdk_display_get_default_seat"),
            gdk_seat_get_pointer: load_sym(hd, "gdk_seat_get_pointer"),
            gdk_device_get_position: load_sym(hd, "gdk_device_get_position"),
            gdk_display_get_monitor_at_point: load_sym(hd, "gdk_display_get_monitor_at_point"),
            gdk_display_get_primary_monitor: load_sym(hd, "gdk_display_get_primary_monitor"),
            gdk_monitor_get_workarea: load_sym(hd, "gdk_monitor_get_workarea"),
            gdk_screen_get_rgba_visual: load_sym(hd, "gdk_screen_get_rgba_visual"),
            gdk_screen_is_composited: load_sym(hd, "gdk_screen_is_composited"),
            gdk_keyval_to_unicode: load_sym(hd, "gdk_keyval_to_unicode"),
            gdk_window_raise: load_sym(hd, "gdk_window_raise"),
            gdk_window_focus: load_sym(hd, "gdk_window_focus"),
            gdk_window_set_skip_taskbar_hint: load_sym(hd, "gdk_window_set_skip_taskbar_hint"),
            gdk_window_set_skip_pager_hint: load_sym(hd, "gdk_window_set_skip_pager_hint"),

            gtk_init: load_sym(hk, "gtk_init"),
            gtk_main: load_sym(hk, "gtk_main"),
            gtk_main_quit: load_sym(hk, "gtk_main_quit"),

            gtk_clipboard_get: load_sym(hk, "gtk_clipboard_get"),
            gtk_clipboard_wait_for_text: load_sym(hk, "gtk_clipboard_wait_for_text"),
            gtk_clipboard_set_text: load_sym(hk, "gtk_clipboard_set_text"),
            gtk_clipboard_wait_for_image: try_load_sym(hk, "gtk_clipboard_wait_for_image"),
            gtk_clipboard_set_image: try_load_sym(hk, "gtk_clipboard_set_image"),
            gtk_clipboard_store: load_sym(hk, "gtk_clipboard_store"),

            gtk_image_new_from_pixbuf: try_load_sym(hk, "gtk_image_new_from_pixbuf"),

            gdk_pixbuf_get_width: try_load_sym(hpb, "gdk_pixbuf_get_width"),
            gdk_pixbuf_get_height: try_load_sym(hpb, "gdk_pixbuf_get_height"),
            gdk_pixbuf_get_pixels: try_load_sym(hpb, "gdk_pixbuf_get_pixels"),
            gdk_pixbuf_get_byte_length: try_load_sym(hpb, "gdk_pixbuf_get_byte_length"),
            gdk_pixbuf_scale_simple: try_load_sym(hpb, "gdk_pixbuf_scale_simple"),
            gdk_pixbuf_new_from_file: try_load_sym(hpb, "gdk_pixbuf_new_from_file"),
            gdk_pixbuf_save: try_load_sym(hpb, "gdk_pixbuf_save"),

            gtk_css_provider_new: load_sym(hk, "gtk_css_provider_new"),
            gtk_css_provider_load_from_data: load_sym(hk, "gtk_css_provider_load_from_data"),
            gtk_style_context_add_provider_for_screen: load_sym(hk, "gtk_style_context_add_provider_for_screen"),
            gtk_widget_get_style_context: load_sym(hk, "gtk_widget_get_style_context"),
            gtk_style_context_add_class: load_sym(hk, "gtk_style_context_add_class"),
            gtk_style_context_remove_class: load_sym(hk, "gtk_style_context_remove_class"),

            gtk_window_new: load_sym(hk, "gtk_window_new"),
            gtk_window_set_title: load_sym(hk, "gtk_window_set_title"),
            gtk_window_set_decorated: load_sym(hk, "gtk_window_set_decorated"),
            gtk_window_set_resizable: load_sym(hk, "gtk_window_set_resizable"),
            gtk_window_set_skip_taskbar_hint: load_sym(hk, "gtk_window_set_skip_taskbar_hint"),
            gtk_window_set_skip_pager_hint: load_sym(hk, "gtk_window_set_skip_pager_hint"),
            gtk_window_set_keep_above: load_sym(hk, "gtk_window_set_keep_above"),
            gtk_window_set_accept_focus: load_sym(hk, "gtk_window_set_accept_focus"),
            gtk_window_set_focus_on_map: load_sym(hk, "gtk_window_set_focus_on_map"),
            gtk_window_set_type_hint: load_sym(hk, "gtk_window_set_type_hint"),
            gtk_window_set_default_size: load_sym(hk, "gtk_window_set_default_size"),
            gtk_window_set_position: load_sym(hk, "gtk_window_set_position"),
            gtk_window_stick: load_sym(hk, "gtk_window_stick"),
            gtk_window_move: load_sym(hk, "gtk_window_move"),
            gtk_window_present: load_sym(hk, "gtk_window_present"),
            gtk_window_present_with_time: load_sym(hk, "gtk_window_present_with_time"),
            gtk_window_is_active: load_sym(hk, "gtk_window_is_active"),

            gtk_widget_set_name: load_sym(hk, "gtk_widget_set_name"),
            gtk_widget_set_size_request: load_sym(hk, "gtk_widget_set_size_request"),
            gtk_widget_set_app_paintable: load_sym(hk, "gtk_widget_set_app_paintable"),
            gtk_widget_get_screen: load_sym(hk, "gtk_widget_get_screen"),
            gtk_widget_set_visual: load_sym(hk, "gtk_widget_set_visual"),
            gtk_widget_get_window: load_sym(hk, "gtk_widget_get_window"),
            gtk_widget_show: load_sym(hk, "gtk_widget_show"),
            gtk_widget_show_all: load_sym(hk, "gtk_widget_show_all"),
            gtk_widget_hide: load_sym(hk, "gtk_widget_hide"),
            gtk_widget_get_visible: load_sym(hk, "gtk_widget_get_visible"),
            gtk_widget_set_no_show_all: load_sym(hk, "gtk_widget_set_no_show_all"),
            gtk_widget_set_can_focus: load_sym(hk, "gtk_widget_set_can_focus"),
            gtk_widget_grab_focus: load_sym(hk, "gtk_widget_grab_focus"),
            gtk_widget_has_focus: load_sym(hk, "gtk_widget_has_focus"),
            gtk_widget_set_tooltip_text: load_sym(hk, "gtk_widget_set_tooltip_text"),
            gtk_widget_set_halign: load_sym(hk, "gtk_widget_set_halign"),
            gtk_widget_set_valign: load_sym(hk, "gtk_widget_set_valign"),
            gtk_widget_set_hexpand: load_sym(hk, "gtk_widget_set_hexpand"),
            gtk_widget_set_opacity: load_sym(hk, "gtk_widget_set_opacity"),
            gtk_widget_destroy: load_sym(hk, "gtk_widget_destroy"),
            gtk_widget_get_allocation: load_sym(hk, "gtk_widget_get_allocation"),

            gtk_container_add: load_sym(hk, "gtk_container_add"),
            gtk_container_remove: load_sym(hk, "gtk_container_remove"),
            gtk_container_get_children: load_sym(hk, "gtk_container_get_children"),
            gtk_container_set_border_width: load_sym(hk, "gtk_container_set_border_width"),

            gtk_box_new: load_sym(hk, "gtk_box_new"),
            gtk_box_pack_start: load_sym(hk, "gtk_box_pack_start"),
            gtk_box_pack_end: load_sym(hk, "gtk_box_pack_end"),
            gtk_box_set_spacing: load_sym(hk, "gtk_box_set_spacing"),

            gtk_grid_new: load_sym(hk, "gtk_grid_new"),
            gtk_grid_set_column_spacing: load_sym(hk, "gtk_grid_set_column_spacing"),
            gtk_grid_set_row_spacing: load_sym(hk, "gtk_grid_set_row_spacing"),
            gtk_grid_attach: load_sym(hk, "gtk_grid_attach"),

            gtk_notebook_new: load_sym(hk, "gtk_notebook_new"),
            gtk_notebook_append_page: load_sym(hk, "gtk_notebook_append_page"),
            gtk_notebook_set_current_page: load_sym(hk, "gtk_notebook_set_current_page"),

            gtk_label_new: load_sym(hk, "gtk_label_new"),
            gtk_label_set_text: load_sym(hk, "gtk_label_set_text"),
            gtk_label_set_markup: load_sym(hk, "gtk_label_set_markup"),
            gtk_label_set_xalign: load_sym(hk, "gtk_label_set_xalign"),
            gtk_label_set_yalign: load_sym(hk, "gtk_label_set_yalign"),
            gtk_label_set_line_wrap: load_sym(hk, "gtk_label_set_line_wrap"),
            gtk_label_set_line_wrap_mode: load_sym(hk, "gtk_label_set_line_wrap_mode"),
            gtk_label_set_lines: load_sym(hk, "gtk_label_set_lines"),
            gtk_label_set_max_width_chars: load_sym(hk, "gtk_label_set_max_width_chars"),
            gtk_label_set_ellipsize: load_sym(hk, "gtk_label_set_ellipsize"),
            gtk_label_set_justify: load_sym(hk, "gtk_label_set_justify"),

            gtk_button_new_with_label: load_sym(hk, "gtk_button_new_with_label"),
            gtk_link_button_new_with_label: load_sym(hk, "gtk_link_button_new_with_label"),
            gtk_separator_new: load_sym(hk, "gtk_separator_new"),

            gtk_search_entry_new: load_sym(hk, "gtk_search_entry_new"),
            gtk_entry_new: load_sym(hk, "gtk_entry_new"),
            gtk_entry_set_text: load_sym(hk, "gtk_entry_set_text"),
            gtk_entry_get_text: load_sym(hk, "gtk_entry_get_text"),
            gtk_entry_set_placeholder_text: load_sym(hk, "gtk_entry_set_placeholder_text"),
            gtk_editable_set_position: load_sym(hk, "gtk_editable_set_position"),

            gtk_check_button_new_with_label: load_sym(hk, "gtk_check_button_new_with_label"),
            gtk_toggle_button_set_active: load_sym(hk, "gtk_toggle_button_set_active"),
            gtk_toggle_button_get_active: load_sym(hk, "gtk_toggle_button_get_active"),

            gtk_combo_box_text_new: load_sym(hk, "gtk_combo_box_text_new"),
            gtk_combo_box_text_append: load_sym(hk, "gtk_combo_box_text_append"),
            gtk_combo_box_set_active_id: load_sym(hk, "gtk_combo_box_set_active_id"),
            gtk_combo_box_get_active_id: load_sym(hk, "gtk_combo_box_get_active_id"),

            gtk_spin_button_new_with_range: load_sym(hk, "gtk_spin_button_new_with_range"),
            gtk_spin_button_set_value: load_sym(hk, "gtk_spin_button_set_value"),
            gtk_spin_button_get_value_as_int: load_sym(hk, "gtk_spin_button_get_value_as_int"),

            gtk_scrolled_window_new: load_sym(hk, "gtk_scrolled_window_new"),
            gtk_scrolled_window_set_policy: load_sym(hk, "gtk_scrolled_window_set_policy"),
            gtk_scrolled_window_get_vadjustment: load_sym(hk, "gtk_scrolled_window_get_vadjustment"),
            gtk_adjustment_get_value: load_sym(hk, "gtk_adjustment_get_value"),
            gtk_adjustment_set_value: load_sym(hk, "gtk_adjustment_set_value"),
            gtk_adjustment_get_page_size: load_sym(hk, "gtk_adjustment_get_page_size"),

            gtk_list_box_new: load_sym(hk, "gtk_list_box_new"),
            gtk_list_box_set_selection_mode: load_sym(hk, "gtk_list_box_set_selection_mode"),
            gtk_list_box_set_activate_on_single_click: load_sym(hk, "gtk_list_box_set_activate_on_single_click"),
            gtk_list_box_select_row: load_sym(hk, "gtk_list_box_select_row"),
            gtk_list_box_get_selected_row: load_sym(hk, "gtk_list_box_get_selected_row"),
            gtk_list_box_get_row_at_index: load_sym(hk, "gtk_list_box_get_row_at_index"),
            gtk_list_box_get_row_at_y: load_sym(hk, "gtk_list_box_get_row_at_y"),
            gtk_list_box_row_new: load_sym(hk, "gtk_list_box_row_new"),

            gtk_dialog_new_with_buttons: load_sym(hk, "gtk_dialog_new_with_buttons"),
            gtk_dialog_get_content_area: load_sym(hk, "gtk_dialog_get_content_area"),

            gtk_menu_new: load_sym(hk, "gtk_menu_new"),
            gtk_menu_shell_append: load_sym(hk, "gtk_menu_shell_append"),
            gtk_menu_item_new_with_label: load_sym(hk, "gtk_menu_item_new_with_label"),
            gtk_check_menu_item_new_with_label: load_sym(hk, "gtk_check_menu_item_new_with_label"),
            gtk_check_menu_item_set_active: load_sym(hk, "gtk_check_menu_item_set_active"),
            gtk_check_menu_item_get_active: load_sym(hk, "gtk_check_menu_item_get_active"),
            gtk_separator_menu_item_new: load_sym(hk, "gtk_separator_menu_item_new"),

            keybinder_init: try_load_sym(hkb, "keybinder_init"),
            keybinder_bind: try_load_sym(hkb, "keybinder_bind"),
            keybinder_unbind: try_load_sym(hkb, "keybinder_unbind"),

            xapp_status_icon_new: try_load_sym(hxa, "xapp_status_icon_new"),
            xapp_status_icon_set_name: try_load_sym(hxa, "xapp_status_icon_set_name"),
            xapp_status_icon_set_icon_name: try_load_sym(hxa, "xapp_status_icon_set_icon_name"),
            xapp_status_icon_set_tooltip_text: try_load_sym(hxa, "xapp_status_icon_set_tooltip_text"),
            xapp_status_icon_set_secondary_menu: try_load_sym(hxa, "xapp_status_icon_set_secondary_menu"),
            xapp_status_icon_set_visible: try_load_sym(hxa, "xapp_status_icon_set_visible"),
        }
    })
}

pub unsafe fn connect_signal(obj: *mut c_void, signal: &str, cb: *const c_void, data: *mut c_void) {
    let cs = CString::new(signal).unwrap();
    (gtk().g_signal_connect_data)(obj, cs.as_ptr(), cb, data, std::ptr::null(), 0);
}

pub fn cstr(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}

pub unsafe fn add_class(widget: *mut c_void, class: &str) {
    let ctx = (gtk().gtk_widget_get_style_context)(widget);
    let cc = cstr(class);
    (gtk().gtk_style_context_add_class)(ctx, cc.as_ptr());
}

pub unsafe fn remove_class(widget: *mut c_void, class: &str) {
    let ctx = (gtk().gtk_widget_get_style_context)(widget);
    let cc = cstr(class);
    (gtk().gtk_style_context_remove_class)(ctx, cc.as_ptr());
}
