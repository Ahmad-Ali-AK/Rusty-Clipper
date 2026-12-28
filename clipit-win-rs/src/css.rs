//! Windows 10 Fluent-inspired CSS stylesheets for the GTK3 popup.

pub const DARK_CSS: &str = r#"
window#clipit-popup { background-color: #202020; border: 1px solid #3c3c3c; border-radius: 8px; }
#clipit-header { padding: 12px 14px 8px 14px; background-color: #202020; }
#clipit-title { color: #f3f3f3; font-size: 16px; font-weight: 700; }
.clipit-header-btn {
    background: transparent; border: none; border-radius: 4px; color: #c8c8c8;
    padding: 4px 8px; font-size: 12px; min-height: 24px; min-width: 24px; box-shadow: none;
}
.clipit-header-btn:hover { background-color: #333333; color: #ffffff; }
.clipit-clear-btn {
    background: transparent; border: none; border-radius: 4px; color: #60cdff;
    padding: 4px 8px; font-size: 12px; font-weight: 600; box-shadow: none;
}
.clipit-clear-btn:hover { background-color: #2e3b44; color: #8adcff; }
#clipit-search-box { padding: 0 12px 8px 12px; }
#clipit-search {
    background-color: #2b2b2b; color: #f3f3f3; border: 1px solid #404040;
    border-bottom: 2px solid #0078d4; border-radius: 4px; padding: 5px 8px;
    font-size: 12.5px; caret-color: #f3f3f3; box-shadow: none;
}
#clipit-scroll { background-color: #202020; }
#clipit-list { background-color: transparent; padding: 2px 10px 10px 10px; }
row.clipit-row {
    background-color: #2b2b2b; border: 1px solid #353535;
    border-left: 3px solid transparent; border-radius: 6px; margin-bottom: 6px; padding: 0;
    transition: background-color 120ms ease, border-color 120ms ease, border-left-color 180ms ease;
}
row.clipit-row:hover { background-color: #333333; border-color: #464646; }
row.clipit-row:selected { background-color: #363636; border-color: #4f4f4f; border-left: 3px solid #0078d4; }
row.clipit-row.pinned { border-left: 3px solid #22c55e; }
row.clipit-row.pinned:selected { border-left: 3px solid #22c55e; }
.clipit-card-inner { padding: 8px 8px 8px 10px; }
.clipit-text { color: #eaeaea; font-size: 12.5px; }
.clipit-meta { color: #9a9a9a; font-size: 10.5px; }
.clipit-pin-badge { color: #4ade80; font-size: 10px; font-weight: 700; }
.clipit-thumb { border-radius: 4px; border: 1px solid #3e3e3e; margin-bottom: 2px; }
.clipit-action-btn {
    background: transparent; border: none; border-radius: 4px; color: #f87171;
    padding: 2px 4px; min-width: 22px; min-height: 22px; font-size: 12px; box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease;
}
.clipit-action-btn:hover { background-color: #474747; color: #ffffff; }
.clipit-action-btn.danger { color: #a8a8a8; }
.clipit-action-btn.danger:hover { background-color: #6e2b2b; color: #ff9c9c; }
.clipit-action-btn.active-pin { color: #22c55e; }
.clipit-action-btn.active-pin:hover { background-color: #1f3d2a; color: #4ade80; }
.clipit-action-btn.unpinned-pin { color: #ef4444; }
.clipit-action-btn.unpinned-pin:hover { background-color: #4a2323; color: #f87171; }
#clipit-empty { color: #9c9c9c; font-size: 13px; padding: 36px 24px; }
#clipit-footer { padding: 6px 12px 8px 12px; border-top: 1px solid #2f2f2f; background-color: #1c1c1c; }
#clipit-footer-hint { color: #888888; font-size: 10.5px; }
#clipit-paused-banner {
    background-color: #4a3519; color: #ffd591; font-size: 11px;
    padding: 4px 12px; border-radius: 4px; margin: 0 12px 6px 12px;
}
"#;

pub const LIGHT_CSS: &str = r#"
window#clipit-popup { background-color: #f3f3f3; border: 1px solid #d0d0d0; border-radius: 8px; }
#clipit-header { padding: 12px 14px 8px 14px; background-color: #f3f3f3; }
#clipit-title { color: #1a1a1a; font-size: 16px; font-weight: 700; }
.clipit-header-btn {
    background: transparent; border: none; border-radius: 4px; color: #444444;
    padding: 4px 8px; font-size: 12px; min-height: 24px; min-width: 24px; box-shadow: none;
}
.clipit-header-btn:hover { background-color: #e2e2e2; color: #000000; }
.clipit-clear-btn {
    background: transparent; border: none; border-radius: 4px; color: #0067c0;
    padding: 4px 8px; font-size: 12px; font-weight: 600; box-shadow: none;
}
.clipit-clear-btn:hover { background-color: #dce9f5; color: #004e98; }
#clipit-search-box { padding: 0 12px 8px 12px; }
#clipit-search {
    background-color: #ffffff; color: #1a1a1a; border: 1px solid #cfcfcf;
    border-bottom: 2px solid #0078d4; border-radius: 4px; padding: 5px 8px;
    font-size: 12.5px; box-shadow: none;
}
#clipit-scroll { background-color: #f3f3f3; }
#clipit-list { background-color: transparent; padding: 2px 10px 10px 10px; }
row.clipit-row {
    background-color: #ffffff; border: 1px solid #e1e1e1;
    border-left: 3px solid transparent; border-radius: 6px; margin-bottom: 6px; padding: 0;
    transition: background-color 120ms ease, border-color 120ms ease, border-left-color 180ms ease;
}
row.clipit-row:hover { background-color: #f9f9f9; border-color: #c8c8c8; }
row.clipit-row:selected { background-color: #eef5fc; border-color: #a9cce8; border-left: 3px solid #0078d4; }
row.clipit-row.pinned { border-left: 3px solid #16a34a; }
row.clipit-row.pinned:selected { border-left: 3px solid #16a34a; }
.clipit-card-inner { padding: 8px 8px 8px 10px; }
.clipit-text { color: #1a1a1a; font-size: 12.5px; }
.clipit-meta { color: #6b6b6b; font-size: 10.5px; }
.clipit-pin-badge { color: #16a34a; font-size: 10px; font-weight: 700; }
.clipit-thumb { border-radius: 4px; border: 1px solid #d4d4d4; margin-bottom: 2px; }
.clipit-action-btn {
    background: transparent; border: none; border-radius: 4px; color: #dc2626;
    padding: 2px 4px; min-width: 22px; min-height: 22px; font-size: 12px; box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease;
}
.clipit-action-btn:hover { background-color: #e4e4e4; color: #111111; }
.clipit-action-btn.danger { color: #666666; }
.clipit-action-btn.danger:hover { background-color: #fde7e9; color: #c42b1c; }
.clipit-action-btn.active-pin { color: #16a34a; }
.clipit-action-btn.active-pin:hover { background-color: #dcfce7; color: #15803d; }
.clipit-action-btn.unpinned-pin { color: #dc2626; }
.clipit-action-btn.unpinned-pin:hover { background-color: #fee2e2; color: #b91c1c; }
#clipit-empty { color: #666666; font-size: 13px; padding: 36px 24px; }
#clipit-footer { padding: 6px 12px 8px 12px; border-top: 1px solid #e0e0e0; background-color: #eaeaea; }
#clipit-footer-hint { color: #5e5e5e; font-size: 10.5px; }
#clipit-paused-banner {
    background-color: #fff4ce; color: #795000; font-size: 11px;
    padding: 4px 12px; border-radius: 4px; margin: 0 12px 6px 12px;
}
"#;
