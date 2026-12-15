//! Style pickers: a row of cards that each show a small drawing of the option, used wherever a setting is a "style".
use crate::util::*;
use gtk::cairo::Context;
use gtk::gdk::RGBA;
use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use std::f64::consts::{PI, TAU};

pub type Draw = fn(&Context, f64, f64, usize, &RGBA, &RGBA);
fn fill(cr: &Context, c: &RGBA, a: f64) { cr.set_source_rgba(c.red() as f64, c.green() as f64, c.blue() as f64, a); let _ = cr.fill(); }
fn rr(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) { let r = r.min(w / 2.0).min(h / 2.0); cr.new_sub_path(); cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0); cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0); cr.arc(x + r, y + h - r, r, PI / 2.0, PI); cr.arc(x + r, y + r, r, PI, 1.5 * PI); cr.close_path(); }

/// Dock: floating, panel, minimal, tiles
pub fn dock(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07);
    let (n, sz, gap) = (4usize, 13.0, 6.0); let row = n as f64 * sz + (n as f64 - 1.0) * gap; let bh = sz + 12.0;
    let (y, x, bw) = if i == 1 { (h - bh, 0.0, w) } else { (h - bh - 6.0, (w - row) / 2.0 - gap, row + 2.0 * gap) };
    match i { 0 | 3 => { rr(cr, x, y, bw, bh, 10.0); fill(cr, fg, 0.16); } 1 => { cr.rectangle(x, y, bw, bh); fill(cr, fg, 0.16); } _ => {} }
    for k in 0..n {
        let ix = (w - row) / 2.0 + k as f64 * (sz + gap); let iy = y + 5.0;
        if i == 3 && k == 1 { rr(cr, ix - 3.0, iy - 3.0, sz + 6.0, sz + 6.0, 6.0); fill(cr, ac, 0.35); }
        rr(cr, ix, iy, sz, sz, 4.0); fill(cr, fg, 0.55);
        if i != 3 && k < 2 { cr.arc(ix + sz / 2.0, iy + sz + 3.0, 1.5, 0.0, TAU); fill(cr, ac, 1.0); }
    }
}
/// Top bar: glass, solid, floating, minimal
pub fn bar(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, ac, 0.22); rr(cr, 0.0, h * 0.45, w, h * 0.2, 0.0); fill(cr, ac, 0.25); // something behind the bar, so transparency shows
    if i == 4 { // island: three separate pills
        for (px, pw) in [(6.0, w * 0.3), (w * 0.5 - w * 0.12, w * 0.24), (w - 6.0 - w * 0.26, w * 0.26)] { rr(cr, px, 5.0, pw, 18.0, 9.0); fill(cr, fg, 0.22); }
        for k in 0..3 { cr.arc(16.0 + k as f64 * 8.0, 14.0, 2.2, 0.0, TAU); fill(cr, if k == 0 { ac } else { fg }, if k == 0 { 1.0 } else { 0.5 }); }
        rr(cr, w / 2.0 - 10.0, 12.0, 20.0, 4.0, 2.0); fill(cr, fg, 0.7); rr(cr, w - 6.0 - w * 0.26 + 8.0, 12.0, 12.0, 4.0, 2.0); fill(cr, fg, 0.5); return;
    }
    let bh = 16.0; let (x, y, bw) = if i == 2 { (8.0, 7.0, w - 16.0) } else { (0.0, 0.0, w) };
    match i { 0 => { cr.rectangle(x, y, bw, bh); fill(cr, fg, 0.12); cr.rectangle(x, y + bh - 1.0, bw, 1.0); fill(cr, fg, 0.25); } 1 => { cr.rectangle(x, y, bw, bh); fill(cr, fg, 0.38); } 2 => { rr(cr, x, y, bw, bh, 8.0); fill(cr, fg, 0.2); } _ => {} }
    let cy = y + bh / 2.0; for k in 0..3 { cr.arc(x + 12.0 + k as f64 * 8.0, cy, 2.2, 0.0, TAU); fill(cr, if k == 0 { ac } else { fg }, if k == 0 { 1.0 } else { 0.5 }); }
    rr(cr, w / 2.0 - 12.0, cy - 2.0, 24.0, 4.0, 2.0); fill(cr, fg, 0.7); rr(cr, x + bw - 36.0, cy - 2.0, 10.0, 4.0, 2.0); fill(cr, fg, 0.5); rr(cr, x + bw - 22.0, cy - 2.0, 10.0, 4.0, 2.0); fill(cr, fg, 0.5);
}
/// Workspace indicator: dots, pill, numbers, lines, app icons (same shapes the bar CSS draws)
pub fn ws(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    let wd = |k: usize| match i { 0 => 9.0, 1 => if k == 1 { 24.0 } else { 10.0 }, 2 => 18.0, 3 => if k == 1 { 28.0 } else { 14.0 }, _ => 16.0 }; let gap = 8.0;
    let total: f64 = (0..4).map(wd).sum::<f64>() + 3.0 * gap; let mut x = (w - total) / 2.0; let cy = h / 2.0; cr.set_font_size(12.0);
    for k in 0..4 { let (on, wk) = (k == 1, wd(k)); let c = if on { ac } else { fg }; let a = if on { 1.0 } else { 0.4 };
        match i { 0 => { rr(cr, x, cy - 4.5, wk, 9.0, 4.5); fill(cr, c, a); }
            1 => { rr(cr, x, cy - 5.0, wk, 10.0, 5.0); fill(cr, c, a); }
            2 => { if on { rr(cr, x, cy - 9.0, wk, 18.0, 9.0); fill(cr, ac, 1.0); } let t = (k + 1).to_string(); let e = cr.text_extents(&t).unwrap(); cr.move_to(x + (wk - e.width()) / 2.0 - e.x_bearing(), cy + e.height() / 2.0); if on { cr.set_source_rgb(0.11, 0.1, 0.12); let _ = cr.show_text(&t); } else { let _ = cr.show_text(&t); fill(cr, fg, 0.6); } }
            3 => { rr(cr, x, cy - 2.0, wk, 4.0, 2.0); fill(cr, c, a); }
            _ => { rr(cr, x, cy - 8.0, wk, 16.0, 4.0); fill(cr, c, if on { 0.9 } else { 0.35 }); } }
        x += wk + gap; }
}

/// Bar widget look: flat, chips, outlined
pub fn wlook(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, ac, 0.16); cr.rectangle(0.0, h / 2.0 - 11.0, w, 22.0); fill(cr, fg, 0.12);
    for k in 0..3 { let (x, ww) = (10.0 + k as f64 * 40.0, 34.0); match i { 1 => { rr(cr, x, h / 2.0 - 8.0, ww, 16.0, 8.0); fill(cr, fg, 0.18); } 2 => { rr(cr, x + 0.5, h / 2.0 - 7.5, ww - 1.0, 15.0, 7.5); cr.set_line_width(1.0); cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, 0.5); let _ = cr.stroke(); } _ => {} }
        rr(cr, x + 8.0, h / 2.0 - 2.0, ww - 16.0, 4.0, 2.0); fill(cr, fg, 0.75); }
}
/// Hover effect: none, highlight, glow, underline (second widget hovered)
pub fn whover(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07);
    for k in 0..3 { let (x, ww) = (10.0 + k as f64 * 40.0, 34.0); let hov = k == 1; let cy = h / 2.0;
        if hov { match i { 1 => { rr(cr, x, cy - 9.0, ww, 18.0, 8.0); fill(cr, fg, 0.22); } 2 => { for g in (1..5).rev() { rr(cr, x - g as f64 * 1.6, cy - 9.0 - g as f64 * 1.6, ww + g as f64 * 3.2, 18.0 + g as f64 * 3.2, 9.0); fill(cr, ac, 0.07); } rr(cr, x, cy - 9.0, ww, 18.0, 8.0); fill(cr, fg, 0.1); } 3 => { rr(cr, x, cy + 7.0, ww, 2.5, 1.0); fill(cr, ac, 1.0); } _ => {} } }
        rr(cr, x + 8.0, cy - 2.0, ww - 16.0, 4.0, 2.0); fill(cr, fg, if hov { 0.95 } else { 0.6 }); }
}
/// Battery: percentage inside, icon and %, % and icon, icon only, percentage only
pub fn battery(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); cr.set_font_size(13.0);
    let icon = |cr: &Context, x: f64, y: f64, inside: bool| { rr(cr, x, y, 30.0, 16.0, 4.0); cr.set_line_width(1.4); cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, 0.8); let _ = cr.stroke(); rr(cr, x + 31.5, y + 5.0, 2.5, 6.0, 1.0); fill(cr, fg, 0.8); rr(cr, x + 2.5, y + 2.5, 18.0, 11.0, 2.5); fill(cr, ac, 1.0);
        if inside { cr.set_source_rgb(0.1, 0.09, 0.11); cr.move_to(x + 8.0, y + 12.0); cr.set_font_size(10.0); let _ = cr.show_text("72"); } };
    let txt = |cr: &Context, x: f64, y: f64| { cr.move_to(x, y); let _ = cr.show_text("72%"); fill(cr, fg, 0.9); };
    let cy = h / 2.0;
    match i { 0 => icon(cr, w / 2.0 - 17.0, cy - 8.0, true), 1 => { icon(cr, w / 2.0 - 36.0, cy - 8.0, false); txt(cr, w / 2.0 + 4.0, cy + 5.0); } 2 => { txt(cr, w / 2.0 - 40.0, cy + 5.0); icon(cr, w / 2.0 + 2.0, cy - 8.0, false); } 3 => icon(cr, w / 2.0 - 17.0, cy - 8.0, false), _ => { cr.set_font_size(18.0); txt(cr, w / 2.0 - 20.0, cy + 6.0); } }
}
/// Dropdown style: soft, sharp, rounded, glass, outline
pub fn popup(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, ac, 0.3); rr(cr, w * 0.55, 0.0, w * 0.5, h, 0.0); fill(cr, ac, 0.25);
    let (r, a) = match i { 1 => (2.0, 0.28), 2 => (16.0, 0.28), 3 => (8.0, 0.12), _ => (8.0, 0.28) }; let (x, y, cw, ch) = (22.0, 8.0, w - 44.0, h - 16.0);
    rr(cr, x, y, cw, ch, r); fill(cr, fg, a); if i == 4 { rr(cr, x, y, cw, ch, r); cr.set_line_width(2.0); cr.set_source_rgba(ac.red() as f64, ac.green() as f64, ac.blue() as f64, 1.0); let _ = cr.stroke(); } if i == 3 { rr(cr, x, y, cw, ch, r); cr.set_line_width(1.0); cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, 0.5); let _ = cr.stroke(); }
    rr(cr, x + 8.0, y + 8.0, 40.0, 5.0, 2.5); fill(cr, fg, 0.8); let br = if i == 2 { 6.0 } else if i == 1 { 1.5 } else { 4.0 };
    rr(cr, x + 8.0, y + 20.0, cw - 16.0, 11.0, br); fill(cr, fg, 0.16); rr(cr, x + 8.0, y + 20.0, (cw - 16.0) * 0.6, 11.0, br); fill(cr, ac, 1.0);
}

/// A row of cards, each with a drawing of the option; `f` gets the index of the one picked.
pub fn style_picker(title: &str, labels: &[&str], sel: usize, draw: Draw, f: impl Fn(usize) + 'static) -> gtk::Widget {
    style_picker_with(title, labels, sel, move |i| {
        let a = gtk::DrawingArea::builder().content_width(132).content_height(76).build();
        a.set_draw_func(move |a, cr, w, h| { let sc = a.style_context(); let fg = sc.color(); let ac = sc.lookup_color("accent_color").unwrap_or(fg); draw(cr, w as f64, h as f64, i, &fg, &ac); }); a.upcast() }, f)
}
/// same, with any widget as the preview of option `i`
pub fn style_picker_with(title: &str, labels: &[&str], sel: usize, mk: impl Fn(usize) -> gtk::Widget, f: impl Fn(usize) + 'static) -> gtk::Widget {
    let f = std::rc::Rc::new(f); let row = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).homogeneous(true).max_children_per_line((labels.len() as u32).min(5)).min_children_per_line(2).column_spacing(8).row_spacing(8).margin_top(12).margin_bottom(12).margin_start(12).margin_end(12).build();
    let mut first: Option<gtk::ToggleButton> = None;
    for (i, l) in labels.iter().enumerate() {
        let b = gtk::ToggleButton::new(); b.add_css_class("scale-card"); let v = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).build();
        let a = mk(i); let t = gtk::Label::new(Some(l)); t.add_css_class("caption"); v.append(&a); v.append(&t); b.set_child(Some(&v));
        if let Some(p) = &first { b.set_group(Some(p)); } else { first = Some(b.clone()); } b.set_active(i == sel);
        let f = f.clone(); b.connect_toggled(move |b| { if b.is_active() && ready() { f(i); } }); row.append(&b);
    }
    let r = adw::PreferencesRow::builder().title(title).activatable(false).child(&row).build(); w(&r)
}

/// Dock layer: above or below windows
pub fn dock_layer(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07);
    let win = |cr: &Context| { rr(cr, 14.0, 8.0, w - 28.0, h - 22.0, 5.0); fill(cr, ac, 0.28); rr(cr, 14.0, 8.0, w - 28.0, 7.0, 3.0); fill(cr, fg, 0.25); };
    let dk = |cr: &Context| { rr(cr, w / 2.0 - 34.0, h - 24.0, 68.0, 17.0, 7.0); fill(cr, fg, 0.5); for k in 0..4 { rr(cr, w / 2.0 - 27.0 + k as f64 * 15.0, h - 21.0, 11.0, 11.0, 3.0); fill(cr, ac, 0.9); } };
    if i == 0 { win(cr); dk(cr); } else { dk(cr); win(cr); }
}
/// Dock visibility: always, smart hide, auto hide
pub fn dock_hide(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07);
    if i > 0 { rr(cr, 14.0, 8.0, w - 28.0, h - 18.0, 5.0); fill(cr, ac, 0.22); }
    let y = if i == 0 { h - 24.0 } else { h - 6.0 }; let a = if i == 0 { 0.5 } else { 0.28 };
    rr(cr, w / 2.0 - 34.0, y, 68.0, 17.0, 7.0); fill(cr, fg, a); if i > 0 { cr.rectangle(w / 2.0 - 34.0, h - 2.0, 68.0, 2.0); fill(cr, ac, 1.0); }
    if i == 0 { for k in 0..4 { rr(cr, w / 2.0 - 27.0 + k as f64 * 15.0, h - 21.0, 11.0, 11.0, 3.0); fill(cr, ac, 0.9); } }
}

/// Light and dark window, drawn in fixed colours so each card shows its own scheme
pub fn scheme(cr: &Context, w: f64, h: f64, i: usize, _fg: &RGBA, ac: &RGBA) {
    let (bg, side, bar, txt) = if i == 0 { ((0.96, 0.96, 0.97), (0.91, 0.91, 0.93), (0.96, 0.96, 0.97), (0.12, 0.12, 0.13)) } else { ((0.12, 0.12, 0.13), (0.16, 0.16, 0.17), (0.12, 0.12, 0.13), (0.95, 0.95, 0.97)) };
    let c = |cr: &Context, v: (f64, f64, f64), a: f64| { cr.set_source_rgba(v.0, v.1, v.2, a); let _ = cr.fill(); };
    rr(cr, 6.0, 4.0, w - 12.0, h - 8.0, 7.0); c(cr, bg, 1.0); rr(cr, 6.0, 4.0, 34.0, h - 8.0, 7.0); c(cr, side, 1.0); cr.rectangle(30.0, 4.0, 10.0, h - 8.0); c(cr, side, 1.0);
    rr(cr, 6.0, 4.0, w - 12.0, 9.0, 5.0); c(cr, bar, 1.0);
    for k in 0..3 { rr(cr, 11.0, 20.0 + k as f64 * 11.0, 24.0, 6.0, 3.0); if k == 0 { fill(cr, ac, 1.0); } else { c(cr, txt, 0.3); } }
    rr(cr, 48.0, 20.0, 52.0, 6.0, 3.0); c(cr, txt, 0.75); rr(cr, 48.0, 32.0, 66.0, 5.0, 2.5); c(cr, txt, 0.3); rr(cr, 48.0, 43.0, 36.0, 12.0, 6.0); fill(cr, ac, 1.0);
}

/// App launcher layout: list or grid
pub fn launcher(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, ac, 0.18); let (x, y, cw, ch) = (14.0, 6.0, w - 28.0, h - 12.0);
    rr(cr, x, y, cw, ch, 7.0); fill(cr, fg, 0.16); rr(cr, x + 6.0, y + 5.0, cw - 12.0, 8.0, 4.0); fill(cr, fg, 0.22);
    if i == 0 { for k in 0..4 { let ry = y + 18.0 + k as f64 * 12.0; if k == 0 { rr(cr, x + 4.0, ry - 1.0, cw - 8.0, 11.0, 4.0); fill(cr, ac, 0.55); } rr(cr, x + 8.0, ry + 1.0, 7.0, 7.0, 2.0); fill(cr, fg, 0.7); rr(cr, x + 20.0, ry + 3.0, 26.0 + (k as f64 * 7.0) % 16.0, 3.0, 1.5); fill(cr, fg, 0.7); rr(cr, x + 62.0, ry + 3.5, cw - 76.0, 2.0, 1.0); fill(cr, fg, 0.3); } }
    else { for r in 0..2 { for c in 0..4 { let (cx, cy) = (x + 12.0 + c as f64 * ((cw - 24.0) / 4.0), y + 20.0 + r as f64 * 22.0); if r == 0 && c == 0 { rr(cr, cx - 4.0, cy - 3.0, 22.0, 21.0, 4.0); fill(cr, ac, 0.55); } rr(cr, cx, cy, 14.0, 12.0, 4.0); fill(cr, fg, 0.7); rr(cr, cx + 1.0, cy + 14.0, 12.0, 2.0, 1.0); fill(cr, fg, 0.4); } } }
}

/// A sketch of the lock/login screen with the layout hyprlock draws (all offsets are the real ones, scaled to the frame).
pub fn lock_mock(cr: &Context, w: f64, h: f64, style: &str, time: &str, date: &str, avatar: &str, field: &str, fg: (f64, f64, f64), csize: f64) {
    let s = h / 1080.0; let col = |a: f64| cr.set_source_rgba(fg.0, fg.1, fg.2, a);
    let text = |t: &str, size: f64, cx: f64, cy: f64, left: bool, a: f64| { if t.is_empty() { return; } let px = size * s; let tw = t.chars().count() as f64 * px * 0.55;
        if px < 6.0 { let x = if left { cx } else { cx - tw / 2.0 }; rr(cr, x, cy - px * 0.4, tw, px * 0.8, px * 0.4); col(a * 0.8); let _ = cr.fill(); return; }
        cr.set_font_size(px); let e = cr.text_extents(t).unwrap(); col(a); cr.move_to(if left { cx - e.x_bearing() } else { cx - e.width() / 2.0 - e.x_bearing() }, cy + e.height() / 2.0); let _ = cr.show_text(t); };
    cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Bold);
    let top = 70.0 + csize / 2.0; let dy = top - 0.36 * csize - 26.0; let left = style == "left"; let lx = 80.0 * s;
    let av = |cr: &Context, cx: f64, cy: f64| { if avatar == "none" { return; } let r = 44.0 * s; if avatar == "rounded" { rr(cr, cx - r, cy - r, 2.0 * r, 2.0 * r, 22.0 * s); } else { cr.new_sub_path(); cr.arc(cx, cy, r, 0.0, TAU); } col(0.2); let _ = cr.fill(); };
    let fl = |cr: &Context, cx: f64, cy: f64| { let (fw, fh) = (240.0 * s, 36.0 * s); let r = match field { "rounded" => 12.0 * s, "square" => 3.0 * s, _ => fh / 2.0 }; rr(cr, cx - fw / 2.0, cy - fh / 2.0, fw, fh, r); col(0.2); let _ = cr.fill(); };
    let fll = |cr: &Context, x: f64, cy: f64| fl(cr, x + 120.0 * s, cy);
    match style {
        "left" => { text(time, csize, lx, top * s, true, 1.0); text(date, 24.0, lx, dy * s, true, 0.85); av(cr, lx + 44.0 * s, h - 190.0 * s); text("user", 20.0, lx, h - 120.0 * s, true, 1.0); fll(cr, lx, h - 70.0 * s); }
        "card" => { rr(cr, w / 2.0 - 170.0 * s, h / 2.0 + 40.0 * s - 128.0 * s, 340.0 * s, 256.0 * s, 26.0 * s); col(0.12); let _ = cr.fill(); text(time, csize, w / 2.0, top * s, false, 1.0); text(date, 24.0, w / 2.0, dy * s, false, 0.85); av(cr, w / 2.0, h / 2.0 - 30.0 * s); text("user", 20.0, w / 2.0, h / 2.0 + 45.0 * s, false, 1.0); fl(cr, w / 2.0, h / 2.0 + 100.0 * s); }
        "minimal" => { text(time, csize, w / 2.0, h / 2.0 - 40.0 * s, false, 1.0); text(date, 24.0, w / 2.0, h / 2.0 - 40.0 * s + 0.36 * csize * s + 34.0 * s, false, 0.85); fl(cr, w / 2.0, h / 2.0 - 40.0 * s + 0.36 * csize * s + 110.0 * s); }
        _ => { text(date, 24.0, w / 2.0, dy * s, false, 0.85); text(time, csize, w / 2.0, top * s, false, 1.0); av(cr, w / 2.0, h / 2.0 + 20.0 * s); text("user", 20.0, w / 2.0, h / 2.0 + 90.0 * s, false, 1.0); fl(cr, w / 2.0, h / 2.0 + 140.0 * s); }
    }
}
/// layout cards: centered, left, card, minimal
pub fn lock_layout(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, ac, 0.2); rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.05);
    let st = ["centered", "left", "card", "minimal"][i]; cr.save().ok(); rr(cr, 0.0, 0.0, w, h, 8.0); cr.clip();
    lock_mock(cr, w, h, st, "12:30", "Tue 15 Dec", "circle", "pill", (fg.red() as f64, fg.green() as f64, fg.blue() as f64), 120.0); cr.restore().ok();
}
/// avatar shape cards: circle, rounded, none
pub fn lock_avatar(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, _ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let (cx, cy, r) = (w / 2.0, h / 2.0, 22.0);
    match i { 0 => { cr.arc(cx, cy, r, 0.0, TAU); fill(cr, fg, 0.4); } 1 => { rr(cr, cx - r, cy - r, 2.0 * r, 2.0 * r, 10.0); fill(cr, fg, 0.4); } _ => { cr.set_font_size(11.0); cr.move_to(cx - 14.0, cy + 4.0); let _ = cr.show_text("none"); fill(cr, fg, 0.5); } }
}
/// password field shape cards: pill, rounded, square
pub fn lock_field(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, _ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let (fw, fh) = (92.0, 24.0); rr(cr, (w - fw) / 2.0, (h - fh) / 2.0, fw, fh, [fh / 2.0, 7.0, 2.0][i]); fill(cr, fg, 0.3);
    for k in 0..4 { cr.arc((w - fw) / 2.0 + 14.0 + k as f64 * 8.0, h / 2.0, 2.0, 0.0, TAU); fill(cr, fg, 0.8); }
}

/// Notification position: six places on the screen
pub fn notify_pos(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); rr(cr, 0.0, 0.0, w, 6.0, 0.0); fill(cr, fg, 0.2);
    let (cw, ch) = (46.0, 17.0); let x = match i % 3 { 0 => w - cw - 8.0, 1 => (w - cw) / 2.0, _ => 8.0 }; let y = if i < 3 { 12.0 } else { h - ch - 8.0 };
    rr(cr, x, y, cw, ch, 5.0); fill(cr, ac, 0.9); rr(cr, x + 6.0, y + 5.0, 22.0, 3.0, 1.5); fill(cr, fg, 0.9); rr(cr, x + 6.0, y + 10.0, 32.0, 2.5, 1.2); fill(cr, fg, 0.5);
}
/// Popup mode of the bar dropdowns: dropdown, floating, offcanvas, floating offcanvas, centered
pub fn popup_mode(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); cr.rectangle(0.0, 0.0, w, 7.0); fill(cr, fg, 0.22);
    match i { 0 => { rr(cr, w - 58.0, 7.0, 50.0, 40.0, 5.0); fill(cr, ac, 0.75); }
        1 => { rr(cr, w - 62.0, 14.0, 50.0, 40.0, 9.0); fill(cr, ac, 0.75); }
        2 => { cr.rectangle(w - 46.0, 7.0, 46.0, h - 7.0); fill(cr, ac, 0.75); }
        3 => { rr(cr, w - 54.0, 13.0, 46.0, h - 21.0, 9.0); fill(cr, ac, 0.75); }
        _ => { rr(cr, w / 2.0 - 26.0, h / 2.0 - 16.0, 52.0, 40.0, 8.0); fill(cr, ac, 0.75); } }
}
/// What a bar widget looks like while its popup is open
pub fn active_effect(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let (cy, ww, hh) = (h / 2.0, 30.0, 20.0);
    for k in 0..3 { let x = 14.0 + k as f64 * 38.0; let on = k == 1;
        if on { match i { 0 => { rr(cr, x, cy - hh / 2.0, ww, hh, 9.0); fill(cr, ac, 1.0); } 1 => { rr(cr, x, cy - hh / 2.0, ww, hh, 9.0); fill(cr, ac, 0.3); }
            2 => { rr(cr, x + 0.75, cy - hh / 2.0 + 0.75, ww - 1.5, hh - 1.5, 9.0); cr.set_line_width(1.5); cr.set_source_rgba(ac.red() as f64, ac.green() as f64, ac.blue() as f64, 1.0); let _ = cr.stroke(); }
            3 => { rr(cr, x, cy + hh / 2.0 - 2.0, ww, 2.0, 1.0); fill(cr, ac, 1.0); } 4 => { for g in (1..5).rev() { rr(cr, x - g as f64 * 1.5, cy - hh / 2.0 - g as f64 * 1.5, ww + g as f64 * 3.0, hh + g as f64 * 3.0, 10.0); fill(cr, ac, 0.07); } } _ => {} } }
        rr(cr, x + 8.0, cy - 2.0, ww - 16.0, 4.0, 2.0); fill(cr, fg, if on && i == 0 { 0.0 } else { 0.7 }); if on && i == 0 { rr(cr, x + 8.0, cy - 2.0, ww - 16.0, 4.0, 2.0); cr.set_source_rgb(1.0, 1.0, 1.0); let _ = cr.fill(); } }
}
/// Width a new window opens with: one third, half, two thirds, full
pub fn win_width(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let f = [0.3333, 0.5, 0.6667, 1.0][i]; let (iw, ih) = (w - 16.0, h - 16.0);
    rr(cr, 8.0, 8.0, iw * f, ih, 4.0); fill(cr, ac, 0.7); rr(cr, 8.0, 8.0, iw * f, 6.0, 3.0); fill(cr, fg, 0.3);
}
/// Where the focused column sits: never centred, always, only when it does not fit
pub fn center_focus(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let cw = 40.0; let xs: [f64; 3] = match i { 0 => [10.0, 54.0, 98.0], 1 => [(w - cw) / 2.0 - 44.0, (w - cw) / 2.0, (w - cw) / 2.0 + 44.0], _ => [14.0, 58.0, 102.0] };
    for (k, x) in xs.iter().enumerate() { rr(cr, *x, 10.0, cw, h - 20.0, 4.0); if k == 1 { fill(cr, ac, 0.8); } else { fill(cr, fg, 0.22); } }
    cr.rectangle(w / 2.0 - 0.5, 4.0, 1.0, h - 8.0); fill(cr, fg, 0.25);
}
/// Control center density: compact, regular, large tiles
pub fn cc_density(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let th = [12.0, 18.0, 26.0][i]; let gap = 5.0; let tw = (w - 24.0 - 2.0 * gap) / 3.0;
    let rows = ((h - 16.0 + gap) / (th + gap)).floor().min(3.0) as usize;
    for r in 0..rows { for c in 0..3 { rr(cr, 12.0 + c as f64 * (tw + gap), 8.0 + r as f64 * (th + gap), tw, th, th / 3.0); if r == 0 && c == 0 { fill(cr, ac, 0.9); } else { fill(cr, fg, 0.24); } } }
}

/// Look of the merged resources chip
pub fn resources_look(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); rr(cr, 12.0, h / 2.0 - 11.0, w - 24.0, 22.0, 11.0); fill(cr, fg, 0.12);
    let n = 3; for k in 0..n { let x = 22.0 + k as f64 * ((w - 44.0) / n as f64);
        if i != 2 { rr(cr, x, h / 2.0 - 4.0, 8.0, 8.0, 4.0); fill(cr, ac, 0.9); }
        let off = if i == 2 { 0.0 } else { 12.0 }; rr(cr, x + off, h / 2.0 - 2.0, if i == 1 { 22.0 } else { 14.0 }, 4.0, 2.0); fill(cr, fg, 0.7); }
}

/// A Material-style theme card: surface, container and primary tones of one palette in the current light/dark scheme
pub fn theme_card(hex: &str, light: bool) -> gtk::Widget {
    let hex = hex.to_string(); let a = gtk::DrawingArea::builder().content_width(132).content_height(76).build();
    a.set_draw_func(move |_, cr, w, h| {
        let (w, h) = (w as f64, h as f64); let c = |s: &str| RGBA::parse(s).unwrap_or(RGBA::BLACK);
        let (bg, fg) = if light { ("#fef7ff", "#1d1b20") } else { ("#141218", "#e6e0e9") };
        let prim = if light { hex.clone() } else { mix(&hex, "#ffffff", 0.6) };
        let surf = mix(bg, &hex, if light { 0.08 } else { 0.14 }); let cont = mix(bg, &hex, if light { 0.2 } else { 0.3 });
        rr(cr, 0.0, 0.0, w, h, 9.0); fill(cr, &c(&surf), 1.0);
        rr(cr, 0.0, 0.0, w, 10.0, 0.0); fill(cr, &c(&cont), 1.0);
        rr(cr, 8.0, 18.0, w * 0.5, 22.0, 6.0); fill(cr, &c(&cont), 1.0); rr(cr, 14.0, 26.0, w * 0.3, 4.0, 2.0); fill(cr, &c(fg), 0.75);
        rr(cr, 8.0, h - 22.0, 46.0, 14.0, 7.0); fill(cr, &c(&prim), 1.0);
        rr(cr, w - 40.0, 18.0, 30.0, 30.0, 15.0); fill(cr, &c(&prim), 0.85);
        rr(cr, w - 40.0, h - 22.0, 30.0, 14.0, 7.0); fill(cr, &c(&mix(&prim, &surf, 0.5)), 1.0);
    }); a.upcast()
}

/// Response curve of an animation preset (spring or easing): the faster it climbs to the top line, the snappier it feels
pub fn anim(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    let (_, _, z, k, _, _) = crate::pages1::ANIMS[i]; rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07);
    let (x0, x1, y0, y1) = (10.0, w - 10.0, h - 12.0, 12.0); cr.set_line_width(1.0); cr.move_to(x0, y1 + (y0 - y1) * 0.0); cr.line_to(x1, y1); cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, 0.25); let _ = cr.stroke();
    let w0 = k.sqrt(); let tmax = 0.5; cr.set_line_width(2.2); cr.set_source_rgba(ac.red() as f64, ac.green() as f64, ac.blue() as f64, 1.0);
    let ymax = 1.0 + if z < 1.0 { (-std::f64::consts::PI * z / (1.0 - z * z).sqrt()).exp() } else { 0.0 }; let sc = 1.0 / ymax.max(1.0);
    for n in 0..=60 { let t = tmax * n as f64 / 60.0;
        let v = if z < 1.0 { let wd = w0 * (1.0 - z * z).sqrt(); 1.0 - (-z * w0 * t).exp() * ((wd * t).cos() + z * w0 / wd * (wd * t).sin()) } else { 1.0 - (-w0 * t).exp() * (1.0 + w0 * t) };
        let (x, y) = (x0 + (x1 - x0) * n as f64 / 60.0, y0 - (y0 - y1) * (v * sc * 0.92)); if n == 0 { cr.move_to(x, y) } else { cr.line_to(x, y) } }
    let _ = cr.stroke();
}

/// Calendar size: a month grid drawn at the relative cell size of each choice
pub fn cal_size(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let cell = [7.0, 9.0, 11.5, 14.0, 17.0][i]; let (cols, rows) = (7.0, 5.0);
    let gw = cell * cols; let (x0, y0) = ((w - gw) / 2.0, (h - cell * rows) / 2.0 + 1.0); let r = (cell * 0.38).max(1.2);
    for rr_ in 0..5 { for c in 0..7 { let (x, y) = (x0 + c as f64 * cell + cell / 2.0, y0 + rr_ as f64 * cell + cell / 2.0);
        if rr_ == 2 && c == 3 { cr.arc(x, y, cell * 0.46, 0.0, TAU); fill(cr, ac, 1.0); } else { cr.arc(x, y, r * 0.55, 0.0, TAU); fill(cr, fg, 0.5); } } }
}

/// Calendar style: how today and the days are drawn (round, square, outline, underline, cards)
pub fn cal_style(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let cell = 14.0; let (x0, y0) = ((w - cell * 7.0) / 2.0, (h - cell * 4.0) / 2.0);
    for r in 0..4 { for c in 0..7 { let (x, y) = (x0 + c as f64 * cell, y0 + r as f64 * cell); let today = r == 1 && c == 3;
        if i == 4 && !today { rr(cr, x + 1.0, y + 1.0, cell - 2.0, cell - 2.0, 4.0); fill(cr, fg, 0.12); }
        if today { match i { 0 => { cr.arc(x + cell / 2.0, y + cell / 2.0, cell * 0.42, 0.0, TAU); fill(cr, ac, 1.0); } 1 | 4 => { rr(cr, x + 1.0, y + 1.0, cell - 2.0, cell - 2.0, 4.0); fill(cr, ac, 1.0); }
            2 => { cr.arc(x + cell / 2.0, y + cell / 2.0, cell * 0.4, 0.0, TAU); cr.set_line_width(1.6); cr.set_source_rgba(ac.red() as f64, ac.green() as f64, ac.blue() as f64, 1.0); let _ = cr.stroke(); }
            _ => { rr(cr, x + 2.0, y + cell - 3.0, cell - 4.0, 2.0, 1.0); fill(cr, ac, 1.0); } } }
        cr.arc(x + cell / 2.0, y + cell / 2.0 - if today && i == 3 { 1.0 } else { 0.0 }, 1.5, 0.0, TAU); fill(cr, fg, if today && matches!(i, 0 | 1 | 4) { 0.0 } else { 0.55 });
        if today && matches!(i, 0 | 1 | 4) { cr.arc(x + cell / 2.0, y + cell / 2.0, 1.5, 0.0, TAU); cr.set_source_rgb(1.0, 1.0, 1.0); let _ = cr.fill(); } } }
}

/// On-screen display look: macOS pill, macOS square, Material vertical pill, Material card, minimal pill
pub fn osd_look(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let (cx, cy) = (w / 2.0, h / 2.0);
    match i {
        0 => { rr(cr, cx - 50.0, h - 30.0, 100.0, 20.0, 10.0); fill(cr, fg, 0.18); rr(cr, cx - 34.0, h - 22.0, 56.0, 4.0, 2.0); fill(cr, fg, 0.3); rr(cr, cx - 34.0, h - 22.0, 34.0, 4.0, 2.0); fill(cr, ac, 1.0); cr.arc(cx - 42.0, h - 20.0, 3.0, 0.0, TAU); fill(cr, fg, 0.8); }
        1 => { rr(cr, cx - 34.0, cy - 30.0, 68.0, 60.0, 12.0); fill(cr, fg, 0.18); cr.arc(cx, cy - 8.0, 9.0, 0.0, TAU); fill(cr, fg, 0.85); for k in 0..10 { rr(cr, cx - 28.0 + k as f64 * 5.7, cy + 14.0, 4.0, 4.0, 1.0); fill(cr, fg, if k < 6 { 0.85 } else { 0.28 }); } }
        2 => { rr(cr, w - 34.0, cy - 32.0, 22.0, 64.0, 11.0); fill(cr, fg, 0.18); rr(cr, w - 31.0, cy - 8.0, 16.0, 24.0, 8.0); fill(cr, ac, 1.0); cr.arc(w - 23.0, cy + 22.0, 3.0, 0.0, TAU); fill(cr, fg, 0.8); }
        3 => { rr(cr, cx - 52.0, 10.0, 104.0, 38.0, 12.0); fill(cr, fg, 0.18); cr.arc(cx - 40.0, 24.0, 6.0, 0.0, TAU); fill(cr, ac, 0.9); rr(cr, cx - 28.0, 21.0, 40.0, 4.0, 2.0); fill(cr, fg, 0.7); rr(cr, cx - 42.0, 35.0, 84.0, 6.0, 3.0); fill(cr, fg, 0.28); rr(cr, cx - 42.0, 35.0, 52.0, 6.0, 3.0); fill(cr, ac, 1.0); }
        _ => { rr(cr, cx - 28.0, h - 28.0, 56.0, 18.0, 9.0); fill(cr, fg, 0.18); cr.arc(cx - 16.0, h - 19.0, 3.0, 0.0, TAU); fill(cr, fg, 0.8); rr(cr, cx - 7.0, h - 21.0, 20.0, 4.0, 2.0); fill(cr, fg, 0.6); }
    }
}

/// Notification look: classic, macOS, Material, compact, side bar
pub fn notify_look(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    rr(cr, 0.0, 0.0, w, h, 8.0); fill(cr, fg, 0.07); let cx = w / 2.0;
    let line = |cr: &Context, x: f64, y: f64, l: f64, a: f64| { rr(cr, x, y, l, 4.0, 2.0); fill(cr, fg, a); };
    match i {
        0 => { rr(cr, cx - 54.0, 12.0, 108.0, 40.0, 10.0); fill(cr, fg, 0.18); rr(cr, cx - 46.0, 20.0, 20.0, 20.0, 5.0); fill(cr, ac, 0.9); line(cr, cx - 20.0, 22.0, 50.0, 0.8); line(cr, cx - 20.0, 32.0, 66.0, 0.4); }
        1 => { rr(cr, cx - 54.0, 8.0, 108.0, 48.0, 14.0); fill(cr, fg, 0.18); rr(cr, cx - 46.0, 14.0, 9.0, 9.0, 2.5); fill(cr, ac, 0.9); line(cr, cx - 32.0, 17.0, 30.0, 0.35); line(cr, cx - 46.0, 28.0, 60.0, 0.85); line(cr, cx - 46.0, 38.0, 84.0, 0.4); }
        2 => { rr(cr, cx - 54.0, 10.0, 108.0, 44.0, 20.0); fill(cr, fg, 0.18); cr.arc(cx - 36.0, 32.0, 12.0, 0.0, TAU); fill(cr, ac, 0.9); line(cr, cx - 18.0, 24.0, 54.0, 0.8); line(cr, cx - 18.0, 35.0, 70.0, 0.4); }
        3 => { rr(cr, cx - 50.0, 20.0, 100.0, 24.0, 12.0); fill(cr, fg, 0.18); cr.arc(cx - 38.0, 32.0, 6.0, 0.0, TAU); fill(cr, ac, 0.9); line(cr, cx - 26.0, 30.0, 60.0, 0.8); }
        _ => { rr(cr, cx - 54.0, 12.0, 108.0, 40.0, 5.0); fill(cr, fg, 0.18); rr(cr, cx - 54.0, 12.0, 4.0, 40.0, 2.0); fill(cr, ac, 1.0); line(cr, cx - 40.0, 22.0, 56.0, 0.8); line(cr, cx - 40.0, 32.0, 74.0, 0.4); }
    }
}
