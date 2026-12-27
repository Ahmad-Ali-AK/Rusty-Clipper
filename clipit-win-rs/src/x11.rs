//! X11 active window capture, terminal detection, and `Ctrl+V`/`Ctrl+Shift+V` paste synthesis
//! via dynamic `libX11.so.6` + `libXtst.so.6`.

use std::ffi::{c_char, c_int, c_ulong, c_void, CStr, CString};

use crate::ffi::{x11, XClassHint};

const REVERT_TO_PARENT: c_int = 2;
const CURRENT_TIME: c_ulong = 0;
const ANY_PROPERTY_TYPE: c_ulong = 0;

const XK_CONTROL_L: c_ulong = 0xffe3;
const XK_CONTROL_R: c_ulong = 0xffe4;
const XK_SHIFT_L: c_ulong = 0xffe1;
const XK_SHIFT_R: c_ulong = 0xffe2;
const XK_ALT_L: c_ulong = 0xffe9;
const XK_ALT_R: c_ulong = 0xffea;
const XK_SUPER_L: c_ulong = 0xffeb;
const XK_SUPER_R: c_ulong = 0xffec;
const XK_V_LOWER: c_ulong = 0x0076;

const TERMINAL_CLASSES: &[&str] = &[
    "gnome-terminal", "gnome-terminal-server", "xfce4-terminal", "mate-terminal",
    "tilix", "kitty", "alacritty", "konsole", "terminator", "xterm", "uxterm",
    "urxvt", "rxvt", "wezterm", "wezterm-gui", "foot", "st", "st-256color",
    "guake", "yakuake", "tilda", "tabby", "hyper", "warp", "org.gnome.console", "kgx",
];

pub struct X11Helper {
    display: *mut c_void,
    net_active: c_ulong,
}

impl X11Helper {
    pub fn open() -> Self {
        let Some(api) = x11() else {
            return Self { display: std::ptr::null_mut(), net_active: 0 };
        };
        unsafe {
            let display = (api.open_display)(std::ptr::null());
            if display.is_null() {
                return Self { display: std::ptr::null_mut(), net_active: 0 };
            }
            let atom_name = CString::new("_NET_ACTIVE_WINDOW").unwrap();
            let net_active = (api.intern_atom)(display, atom_name.as_ptr(), 0);
            Self { display, net_active }
        }
    }

    pub fn get_active_window(&self) -> c_ulong {
        let Some(api) = x11() else { return 0 };
        if self.display.is_null() {
            return 0;
        }
        unsafe {
            let root = (api.default_root_window)(self.display);
            let mut actual_type: c_ulong = 0;
            let mut actual_format: c_int = 0;
            let mut nitems: c_ulong = 0;
            let mut bytes_after: c_ulong = 0;
            let mut prop: *mut c_void = std::ptr::null_mut();
            let status = (api.get_window_property)(
                self.display, root, self.net_active, 0, 1, 0, ANY_PROPERTY_TYPE,
                &mut actual_type, &mut actual_format, &mut nitems, &mut bytes_after, &mut prop,
            );
            if status == 0 && !prop.is_null() && nitems > 0 {
                let win = *(prop as *const c_ulong);
                (api.x_free)(prop);
                if win != 0 {
                    return win;
                }
            } else if !prop.is_null() {
                (api.x_free)(prop);
            }
            let mut focus: c_ulong = 0;
            let mut revert: c_int = 0;
            (api.get_input_focus)(self.display, &mut focus, &mut revert);
            if focus > 1 { focus } else { 0 }
        }
    }

    pub fn is_terminal_window(&self, window_id: c_ulong) -> bool {
        let Some(api) = x11() else { return false };
        if self.display.is_null() || window_id == 0 {
            return false;
        }
        unsafe {
            let mut hint = XClassHint { res_name: std::ptr::null_mut(), res_class: std::ptr::null_mut() };
            if (api.get_class_hint)(self.display, window_id, &mut hint) != 0 {
                let name = if !hint.res_name.is_null() {
                    let s = CStr::from_ptr(hint.res_name).to_string_lossy().to_lowercase();
                    (api.x_free)(hint.res_name as *mut c_void);
                    s
                } else {
                    String::new()
                };
                let class = if !hint.res_class.is_null() {
                    let s = CStr::from_ptr(hint.res_class).to_string_lossy().to_lowercase();
                    (api.x_free)(hint.res_class as *mut c_void);
                    s
                } else {
                    String::new()
                };
                return TERMINAL_CLASSES.contains(&name.as_str())
                    || TERMINAL_CLASSES.contains(&class.as_str());
            }
        }
        false
    }

    pub fn focus_and_paste(&self, window_id: c_ulong, terminal_shift_paste: bool) -> bool {
        let Some(api) = x11() else { return false };
        if self.display.is_null() {
            return false;
        }
        unsafe {
            let use_shift = if window_id != 0 {
                let t = terminal_shift_paste && self.is_terminal_window(window_id);
                (api.set_input_focus)(self.display, window_id, REVERT_TO_PARENT, CURRENT_TIME);
                (api.sync)(self.display, 0);
                t
            } else {
                false
            };

            let mut keymap = [0u8; 32];
            (api.query_keymap)(self.display, keymap.as_mut_ptr() as *mut c_char);
            for ks in [
                XK_SUPER_L, XK_SUPER_R, XK_ALT_L, XK_ALT_R,
                XK_SHIFT_L, XK_SHIFT_R, XK_CONTROL_L, XK_CONTROL_R, XK_V_LOWER,
            ] {
                let kc = (api.keysym_to_keycode)(self.display, ks) as usize;
                if kc > 0 {
                    let byte_idx = kc >> 3;
                    let mask = 1u8 << (kc & 7);
                    if byte_idx < 32 && (keymap[byte_idx] & mask) != 0 {
                        (api.fake_key_event)(self.display, kc as u32, 0, CURRENT_TIME);
                    }
                }
            }
            (api.sync)(self.display, 0);

            let ctrl_kc = (api.keysym_to_keycode)(self.display, XK_CONTROL_L) as u32;
            let shift_kc = (api.keysym_to_keycode)(self.display, XK_SHIFT_L) as u32;
            let v_kc = (api.keysym_to_keycode)(self.display, XK_V_LOWER) as u32;
            if ctrl_kc == 0 || v_kc == 0 {
                return false;
            }
            (api.fake_key_event)(self.display, ctrl_kc, 1, CURRENT_TIME);
            if use_shift && shift_kc != 0 {
                (api.fake_key_event)(self.display, shift_kc, 1, CURRENT_TIME);
            }
            (api.fake_key_event)(self.display, v_kc, 1, CURRENT_TIME);
            (api.fake_key_event)(self.display, v_kc, 0, CURRENT_TIME);
            if use_shift && shift_kc != 0 {
                (api.fake_key_event)(self.display, shift_kc, 0, CURRENT_TIME);
            }
            (api.fake_key_event)(self.display, ctrl_kc, 0, CURRENT_TIME);
            (api.flush)(self.display);
            true
        }
    }
}

impl Drop for X11Helper {
    fn drop(&mut self) {
        if !self.display.is_null() {
            if let Some(api) = x11() {
                unsafe {
                    (api.close_display)(self.display);
                }
            }
            self.display = std::ptr::null_mut();
        }
    }
}
