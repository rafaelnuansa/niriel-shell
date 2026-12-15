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
