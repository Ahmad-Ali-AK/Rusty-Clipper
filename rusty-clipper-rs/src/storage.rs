//! SQLite clipboard history store (via dynamic `libsqlite3.so.0`).
//! Low-memory configuration: WAL mode + 512 KB page cache cap.

use std::ffi::{c_void, CStr, CString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ffi::{sqlite, SQLITE_DONE, SQLITE_OK, SQLITE_ROW, SQLITE_TRANSIENT};

#[derive(Clone, Debug)]
pub struct HistoryItem {
    pub id: i64,
    pub kind: String,
    pub content: String,
    pub preview: String,
    pub digest: String,
    pub pinned: bool,
    pub created_at: f64,
    pub width: i32,
    pub height: i32,
    pub thumb_name: Option<String>,
}

pub fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[repr(C)]
struct Tm {
    tm_sec: i32,
    tm_min: i32,
    tm_hour: i32,
    tm_mday: i32,
    tm_mon: i32,
    tm_year: i32,
    tm_wday: i32,
    tm_yday: i32,
    tm_isdst: i32,
    tm_gmtoff: i64,
    tm_zone: *const std::ffi::c_char,
}

extern "C" {
    fn localtime_r(timep: *const i64, result: *mut Tm) -> *mut Tm;
}

pub fn format_time_ago(ts: f64) -> String {
    let t = ts as i64;
    let now = now_secs() as i64;
    let mut tm = Tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };
    let mut now_tm = Tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };

    let (ok_t, ok_now) = unsafe {
        (
            !localtime_r(&t, &mut tm).is_null(),
            !localtime_r(&now, &mut now_tm).is_null(),
        )
    };
    if !ok_t {
        return String::new();
    }

    let ampm = if tm.tm_hour >= 12 { "PM" } else { "AM" };
    let hour12 = match tm.tm_hour % 12 {
        0 => 12,
        h => h,
    };
    let time_str = format!("{hour12}:{:02} {ampm}", tm.tm_min);

    if ok_now && tm.tm_year == now_tm.tm_year && tm.tm_yday == now_tm.tm_yday {
        return time_str;
    }

    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mon = MONTHS.get(tm.tm_mon as usize).copied().unwrap_or("");
    if ok_now && tm.tm_year == now_tm.tm_year {
        format!("{mon} {}, {time_str}", tm.tm_mday)
    } else {
        format!("{mon} {}, {} {time_str}", tm.tm_mday, tm.tm_year + 1900)
    }
}

pub fn make_preview(text: &str, max_chars: usize) -> String {
    let lines: Vec<&str> = text
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(4)
        .collect();
    let compact = if lines.is_empty() {
        text.trim().to_string()
    } else {
        lines.join("\n")
    };
    if compact.chars().count() > max_chars {
        let mut s: String = compact.chars().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        s
    } else {
        compact
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut hex = String::with_capacity(64);
    for word in h {
        hex.push_str(&format!("{word:08x}"));
    }
    hex
}

pub fn text_digest(text: &str) -> String {
    let mut buf = Vec::with_capacity(5 + text.len());
    buf.extend_from_slice(b"text:");
    buf.extend_from_slice(text.as_bytes());
    sha256_hex(&buf)
}

pub fn image_digest(pixels: &[u8], width: i32, height: i32) -> String {
    let mut buf = Vec::with_capacity(14 + pixels.len().min(65536));
    buf.extend_from_slice(b"img:");
    buf.extend_from_slice(&width.to_be_bytes());
    buf.extend_from_slice(&height.to_be_bytes());
    if pixels.len() <= 65536 {
        buf.extend_from_slice(pixels);
    } else {
        // Fast sampling for large screenshots to avoid hashing megabytes on main thread
        let step = pixels.len() / 65536;
        for &b in pixels.iter().step_by(step.max(1)).take(65536) {
            buf.push(b);
        }
    }
    sha256_hex(&buf)
}

pub struct HistoryStore {
    db: *mut c_void,
    images_dir: PathBuf,
}

unsafe fn col_string(stmt: *mut c_void, idx: i32) -> String {
    let p = (sqlite().column_text)(stmt, idx);
    if p.is_null() {
        return String::new();
    }
    CStr::from_ptr(p as *const _).to_string_lossy().into_owned()
}

impl HistoryStore {
    pub fn open(data_dir: &Path) -> Self {
        let _ = fs::create_dir_all(data_dir);
        let images_dir = data_dir.join("images");
        let _ = fs::create_dir_all(&images_dir);
        let db_path = data_dir.join("history.db");
        let cpath = CString::new(db_path.to_string_lossy().as_bytes()).unwrap();
        let mut db: *mut c_void = std::ptr::null_mut();
        unsafe {
            let rc = (sqlite().open)(cpath.as_ptr(), &mut db);
            assert!(rc == SQLITE_OK && !db.is_null(), "Failed to open SQLite DB");
        }
        let store = Self { db, images_dir };
        store.exec("PRAGMA journal_mode=WAL;");
        store.exec("PRAGMA synchronous=NORMAL;");
        store.exec("PRAGMA cache_size=-512;");
        store.exec("PRAGMA temp_store=MEMORY;");
        store.exec(
            "CREATE TABLE IF NOT EXISTS items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                content TEXT NOT NULL,
                preview TEXT NOT NULL,
                digest TEXT NOT NULL UNIQUE,
                pinned INTEGER NOT NULL DEFAULT 0,
                created_at REAL NOT NULL,
                byte_size INTEGER NOT NULL DEFAULT 0,
                width INTEGER NOT NULL DEFAULT 0,
                height INTEGER NOT NULL DEFAULT 0,
                thumb_name TEXT
            );",
        );
        store.exec("CREATE INDEX IF NOT EXISTS idx_items_sort ON items (pinned DESC, created_at DESC);");
        store.exec("CREATE INDEX IF NOT EXISTS idx_items_created ON items (created_at DESC);");
        store
    }

    fn exec(&self, sql: &str) {
        let csql = CString::new(sql).unwrap();
        unsafe {
            let mut err: *mut std::ffi::c_char = std::ptr::null_mut();
            let _ = (sqlite().exec)(self.db, csql.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), &mut err);
            if !err.is_null() {
                (sqlite().free)(err as *mut c_void);
            }
        }
    }

    fn prepare(&self, sql: &str) -> *mut c_void {
        let csql = CString::new(sql).unwrap();
        let mut stmt: *mut c_void = std::ptr::null_mut();
        unsafe {
            let rc = (sqlite().prepare_v2)(self.db, csql.as_ptr(), -1, &mut stmt, std::ptr::null_mut());
            assert!(rc == SQLITE_OK && !stmt.is_null(), "SQLite prepare failed");
        }
        stmt
    }

    pub fn add_text(
        &self,
        text: &str,
        max_items: usize,
        max_bytes: usize,
        ignore_whitespace_only: bool,
    ) -> Option<i64> {
        if text.is_empty() || text.len() > max_bytes {
            return None;
        }
        if ignore_whitespace_only && text.trim().is_empty() {
            return None;
        }
        let digest = text_digest(text);
        let preview = make_preview(text, 240);
        let now = now_secs();
        let mut item_id: Option<i64> = None;

        unsafe {
            let sel = self.prepare("SELECT id FROM items WHERE digest = ?");
            (sqlite().bind_text)(sel, 1, digest.as_ptr() as *const _, digest.len() as i32, SQLITE_TRANSIENT);
            if (sqlite().step)(sel) == SQLITE_ROW {
                item_id = Some((sqlite().column_int64)(sel, 0));
            }
            (sqlite().finalize)(sel);

            if let Some(id) = item_id {
                let upd = self.prepare("UPDATE items SET created_at = ?, preview = ? WHERE id = ?");
                (sqlite().bind_double)(upd, 1, now);
                (sqlite().bind_text)(upd, 2, preview.as_ptr() as *const _, preview.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_int64)(upd, 3, id);
                (sqlite().step)(upd);
                (sqlite().finalize)(upd);
            } else {
                let ins = self.prepare(
                    "INSERT INTO items (kind, content, preview, digest, pinned, created_at, byte_size) VALUES ('text', ?, ?, ?, 0, ?, ?)",
                );
                (sqlite().bind_text)(ins, 1, text.as_ptr() as *const _, text.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_text)(ins, 2, preview.as_ptr() as *const _, preview.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_text)(ins, 3, digest.as_ptr() as *const _, digest.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_double)(ins, 4, now);
                (sqlite().bind_int64)(ins, 5, text.len() as i64);
                if (sqlite().step)(ins) == SQLITE_DONE {
                    item_id = Some((sqlite().last_insert_rowid)(self.db));
                }
                (sqlite().finalize)(ins);
            }
        }
        self.trim(max_items);
        item_id
    }

    pub fn images_dir(&self) -> &Path {
        &self.images_dir
    }

    pub fn add_image(
        &self,
        file_name: &str,
        thumb_name: &str,
        width: i32,
        height: i32,
        digest: &str,
        byte_size: i64,
        max_items: usize,
    ) -> Option<i64> {
        let preview = format!("Screenshot ({width}×{height})");
        let now = now_secs();
        let mut item_id: Option<i64> = None;

        unsafe {
            let sel = self.prepare("SELECT id FROM items WHERE digest = ?");
            (sqlite().bind_text)(sel, 1, digest.as_ptr() as *const _, digest.len() as i32, SQLITE_TRANSIENT);
            if (sqlite().step)(sel) == SQLITE_ROW {
                item_id = Some((sqlite().column_int64)(sel, 0));
            }
            (sqlite().finalize)(sel);

            if let Some(id) = item_id {
                let upd = self.prepare("UPDATE items SET created_at = ?, preview = ? WHERE id = ?");
                (sqlite().bind_double)(upd, 1, now);
                (sqlite().bind_text)(upd, 2, preview.as_ptr() as *const _, preview.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_int64)(upd, 3, id);
                (sqlite().step)(upd);
                (sqlite().finalize)(upd);
            } else {
                let ins = self.prepare(
                    "INSERT INTO items (kind, content, preview, digest, pinned, created_at, byte_size, width, height, thumb_name) VALUES ('image', ?, ?, ?, 0, ?, ?, ?, ?, ?)",
                );
                (sqlite().bind_text)(ins, 1, file_name.as_ptr() as *const _, file_name.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_text)(ins, 2, preview.as_ptr() as *const _, preview.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_text)(ins, 3, digest.as_ptr() as *const _, digest.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_double)(ins, 4, now);
                (sqlite().bind_int64)(ins, 5, byte_size);
                (sqlite().bind_int64)(ins, 6, width as i64);
                (sqlite().bind_int64)(ins, 7, height as i64);
                (sqlite().bind_text)(ins, 8, thumb_name.as_ptr() as *const _, thumb_name.len() as i32, SQLITE_TRANSIENT);
                if (sqlite().step)(ins) == SQLITE_DONE {
                    item_id = Some((sqlite().last_insert_rowid)(self.db));
                }
                (sqlite().finalize)(ins);
            }
        }
        self.trim(max_items);
        item_id
    }

    fn remove_image_files(&self, file_name: &str, thumb_name: Option<&str>) {
        if !file_name.is_empty() {
            let _ = fs::remove_file(self.images_dir.join(file_name));
        }
        if let Some(t) = thumb_name {
            if !t.is_empty() {
                let _ = fs::remove_file(self.images_dir.join(t));
            }
        }
    }

    pub fn list_items(&self, query: &str, pinned_on_top: bool, limit: usize) -> Vec<HistoryItem> {
        let order = if pinned_on_top { "pinned DESC, created_at DESC" } else { "created_at DESC" };
        let q = query.trim();
        let mut out = Vec::new();
        unsafe {
            let stmt = if q.is_empty() {
                let sql = format!(
                    "SELECT id, kind, content, preview, digest, pinned, created_at, width, height, thumb_name FROM items ORDER BY {order} LIMIT ?"
                );
                let s = self.prepare(&sql);
                (sqlite().bind_int64)(s, 1, limit as i64);
                s
            } else {
                let escaped = q
                    .replace('\\', "\\\\")
                    .replace('%', "\\%")
                    .replace('_', "\\_");
                let like = format!("%{escaped}%");
                let sql = format!(
                    "SELECT id, kind, content, preview, digest, pinned, created_at, width, height, thumb_name FROM items WHERE (content LIKE ? ESCAPE '\\' COLLATE NOCASE OR preview LIKE ? ESCAPE '\\' COLLATE NOCASE) ORDER BY {order} LIMIT ?"
                );
                let s = self.prepare(&sql);
                (sqlite().bind_text)(s, 1, like.as_ptr() as *const _, like.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_text)(s, 2, like.as_ptr() as *const _, like.len() as i32, SQLITE_TRANSIENT);
                (sqlite().bind_int64)(s, 3, limit as i64);
                s
            };
            while (sqlite().step)(stmt) == SQLITE_ROW {
                let tname = col_string(stmt, 9);
                out.push(HistoryItem {
                    id: (sqlite().column_int64)(stmt, 0),
                    kind: col_string(stmt, 1),
                    content: col_string(stmt, 2),
                    preview: col_string(stmt, 3),
                    digest: col_string(stmt, 4),
                    pinned: (sqlite().column_int64)(stmt, 5) != 0,
                    created_at: (sqlite().column_double)(stmt, 6),
                    width: (sqlite().column_int64)(stmt, 7) as i32,
                    height: (sqlite().column_int64)(stmt, 8) as i32,
                    thumb_name: if tname.is_empty() { None } else { Some(tname) },
                });
            }
            (sqlite().finalize)(stmt);
        }
        out
    }

    pub fn toggle_pin(&self, item_id: i64) -> bool {
        let mut new_state = false;
        unsafe {
            let sel = self.prepare("SELECT pinned FROM items WHERE id = ?");
            (sqlite().bind_int64)(sel, 1, item_id);
            if (sqlite().step)(sel) == SQLITE_ROW {
                new_state = (sqlite().column_int64)(sel, 0) == 0;
            }
            (sqlite().finalize)(sel);

            let upd = self.prepare("UPDATE items SET pinned = ? WHERE id = ?");
            (sqlite().bind_int64)(upd, 1, if new_state { 1 } else { 0 });
            (sqlite().bind_int64)(upd, 2, item_id);
            (sqlite().step)(upd);
            (sqlite().finalize)(upd);
        }
        new_state
    }

    pub fn delete_item(&self, item_id: i64) {
        let mut img_files: Option<(String, String)> = None;
        unsafe {
            let sel = self.prepare("SELECT kind, content, thumb_name FROM items WHERE id = ?");
            (sqlite().bind_int64)(sel, 1, item_id);
            if (sqlite().step)(sel) == SQLITE_ROW && col_string(sel, 0) == "image" {
                img_files = Some((col_string(sel, 1), col_string(sel, 2)));
            }
            (sqlite().finalize)(sel);

            let del = self.prepare("DELETE FROM items WHERE id = ?");
            (sqlite().bind_int64)(del, 1, item_id);
            (sqlite().step)(del);
            (sqlite().finalize)(del);
        }
        if let Some((f, t)) = img_files {
            self.remove_image_files(&f, Some(&t));
        }
    }

    pub fn clear_unpinned(&self) -> i32 {
        let mut to_remove = Vec::new();
        unsafe {
            let sel = self.prepare("SELECT content, thumb_name FROM items WHERE pinned = 0 AND kind = 'image'");
            while (sqlite().step)(sel) == SQLITE_ROW {
                to_remove.push((col_string(sel, 0), col_string(sel, 1)));
            }
            (sqlite().finalize)(sel);

            let del = self.prepare("DELETE FROM items WHERE pinned = 0");
            (sqlite().step)(del);
            (sqlite().finalize)(del);
            let changed = (sqlite().changes)(self.db);
            for (f, t) in to_remove {
                self.remove_image_files(&f, Some(&t));
            }
            changed
        }
    }

    pub fn trim(&self, max_items: usize) {
        let keep = max_items.max(5) as i64;
        let mut to_remove = Vec::new();
        unsafe {
            let sel = self.prepare(
                "SELECT content, thumb_name FROM items WHERE kind = 'image' AND id IN (
                    SELECT id FROM items WHERE pinned = 0 ORDER BY created_at DESC LIMIT -1 OFFSET ?
                )",
            );
            (sqlite().bind_int64)(sel, 1, keep);
            while (sqlite().step)(sel) == SQLITE_ROW {
                to_remove.push((col_string(sel, 0), col_string(sel, 1)));
            }
            (sqlite().finalize)(sel);

            let del = self.prepare(
                "DELETE FROM items WHERE id IN (
                    SELECT id FROM items WHERE pinned = 0 ORDER BY created_at DESC LIMIT -1 OFFSET ?
                )",
            );
            (sqlite().bind_int64)(del, 1, keep);
            (sqlite().step)(del);
            (sqlite().finalize)(del);
        }
        for (f, t) in to_remove {
            self.remove_image_files(&f, Some(&t));
        }
    }

    pub fn prune_expired(&self, ttl_minutes: u64) -> i32 {
        if ttl_minutes == 0 {
            return 0;
        }
        let cutoff = now_secs() - (ttl_minutes as f64) * 60.0;
        let mut to_remove = Vec::new();
        unsafe {
            let sel = self.prepare(
                "SELECT content, thumb_name FROM items WHERE pinned = 0 AND kind = 'image' AND created_at < ?",
            );
            (sqlite().bind_double)(sel, 1, cutoff);
            while (sqlite().step)(sel) == SQLITE_ROW {
                to_remove.push((col_string(sel, 0), col_string(sel, 1)));
            }
            (sqlite().finalize)(sel);

            let del = self.prepare("DELETE FROM items WHERE pinned = 0 AND created_at < ?");
            (sqlite().bind_double)(del, 1, cutoff);
            (sqlite().step)(del);
            (sqlite().finalize)(del);
            let changed = (sqlite().changes)(self.db);
            for (f, t) in to_remove {
                self.remove_image_files(&f, Some(&t));
            }
            changed
        }
    }

    pub fn stats(&self) -> (i64, i64) {
        let mut total = 0;
        let mut pinned = 0;
        unsafe {
            let sel = self.prepare("SELECT COUNT(*), COALESCE(SUM(pinned), 0) FROM items");
            if (sqlite().step)(sel) == SQLITE_ROW {
                total = (sqlite().column_int64)(sel, 0);
                pinned = (sqlite().column_int64)(sel, 1);
            }
            (sqlite().finalize)(sel);
        }
        (total, pinned)
    }
}

impl Drop for HistoryStore {
    fn drop(&mut self) {
        if !self.db.is_null() {
            unsafe {
                (sqlite().close)(self.db);
            }
            self.db = std::ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_lifecycle() {
        let dir = std::env::temp_dir().join(format!("rusty_clipper_store_test_{}", std::process::id()));
        let store = HistoryStore::open(&dir);

        assert!(store.add_text("   \n\t ", 50, 1024, true).is_none());
        let a = store.add_text("Hello world", 50, 1024, true).unwrap();
        let b = store.add_text("Second clip", 50, 1024, true).unwrap();

        let a2 = store.add_text("Hello world", 50, 1024, true).unwrap();
        assert_eq!(a, a2);
        let items = store.list_items("", true, 50);
        assert_eq!(items[0].content, "Hello world");
        assert_eq!(items[1].content, "Second clip");

        assert!(store.toggle_pin(b));
        assert_eq!(store.clear_unpinned(), 1);
        assert_eq!(store.stats(), (1, 1));

        for i in 0..10 {
            store.add_text(&format!("clip {i}"), 5, 1024, true);
        }
        assert_eq!(store.stats(), (6, 1));

        let matches = store.list_items("clip 9", true, 50);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].content, "clip 9");

        // Special characters in search (% and _ and case-insensitive)
        store.add_text("100%_fast_rust", 50, 1024, true);
        assert_eq!(store.list_items("100%_FAST", true, 50).len(), 1);
        assert_eq!(store.list_items("%_", true, 50).len(), 1);

        drop(store);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn ttl_prune_keeps_pinned() {
        let dir = std::env::temp_dir().join(format!("rusty_clipper_ttl_test_{}", std::process::id()));
        let store = HistoryStore::open(&dir);
        let pinned_id = store.add_text("pinned old", 50, 1024, true).unwrap();
        let unpinned_id = store.add_text("unpinned old", 50, 1024, true).unwrap();
        store.toggle_pin(pinned_id);

        // Backdate both entries by 10 minutes
        let old_ts = now_secs() - 600.0;
        unsafe {
            let upd = store.prepare("UPDATE items SET created_at = ? WHERE id IN (?, ?)");
            (sqlite().bind_double)(upd, 1, old_ts);
            (sqlite().bind_int64)(upd, 2, pinned_id);
            (sqlite().bind_int64)(upd, 3, unpinned_id);
            (sqlite().step)(upd);
            (sqlite().finalize)(upd);
        }

        // Infinite TTL (0) removes nothing
        assert_eq!(store.prune_expired(0), 0);
        assert_eq!(store.stats(), (2, 1));

        // 5 minute TTL removes only the unpinned expired item
        assert_eq!(store.prune_expired(5), 1);
        assert_eq!(store.stats(), (1, 1));

        drop(store);
        let _ = fs::remove_dir_all(&dir);
    }
}
