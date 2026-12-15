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
/// Workspace indicator: dots, pill, numbers, lines, app icons
pub fn ws(cr: &Context, w: f64, h: f64, i: usize, fg: &RGBA, ac: &RGBA) {
    let wd = |k: usize| match i { 0 => 9.0, 1 => if k == 1 { 22.0 } else { 9.0 }, 2 => 10.0, 3 => 16.0, _ => 15.0 }; let gap = 9.0;
    let total: f64 = (0..4).map(wd).sum::<f64>() + 3.0 * gap; let mut x = (w - total) / 2.0; let cy = h / 2.0; cr.set_font_size(14.0);
    for k in 0..4 { let (on, wk) = (k == 1, wd(k)); let c = if on { ac } else { fg }; let a = if on { 1.0 } else { 0.45 };
        match i { 0 | 1 => { rr(cr, x, cy - 4.5, wk, 9.0, 4.5); fill(cr, c, a); }
            2 => { cr.move_to(x, cy + 5.0); let _ = cr.show_text(&(k + 1).to_string()); fill(cr, c, a.max(0.6)); }
            3 => { rr(cr, x, cy + 6.0, wk, if on { 3.0 } else { 2.0 }, 1.0); fill(cr, c, a); rr(cr, x + 3.0, cy - 8.0, wk - 6.0, 8.0, 2.0); fill(cr, fg, 0.12); }
            _ => { rr(cr, x, cy - 7.5, wk, 15.0, 4.0); fill(cr, c, if on { 0.9 } else { 0.35 }); } }
        x += wk + gap; }
}

/// A row of cards, each with a drawing of the option; `f` gets the index of the one picked.
pub fn style_picker(title: &str, labels: &[&str], sel: usize, draw: Draw, f: impl Fn(usize) + 'static) -> gtk::Widget {
    style_picker_with(title, labels, sel, move |i| {
        let a = gtk::DrawingArea::builder().content_width(132).content_height(76).build();
        a.set_draw_func(move |a, cr, w, h| { let sc = a.style_context(); let fg = sc.color(); let ac = sc.lookup_color("accent_color").unwrap_or(fg); draw(cr, w as f64, h as f64, i, &fg, &ac); }); a.upcast() }, f)
}
/// same, with any widget as the preview of option `i`
pub fn style_picker_with(title: &str, labels: &[&str], sel: usize, mk: impl Fn(usize) -> gtk::Widget, f: impl Fn(usize) + 'static) -> gtk::Widget {
    let f = std::rc::Rc::new(f); let row = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).homogeneous(true).max_children_per_line(labels.len() as u32).min_children_per_line(2).column_spacing(8).row_spacing(8).margin_top(12).margin_bottom(12).margin_start(12).margin_end(12).build();
    let mut first: Option<gtk::ToggleButton> = None;
    for (i, l) in labels.iter().enumerate() {
        let b = gtk::ToggleButton::new(); b.add_css_class("scale-card"); let v = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).build();
        let a = mk(i); let t = gtk::Label::new(Some(l)); t.add_css_class("caption"); v.append(&a); v.append(&t); b.set_child(Some(&v));
        if let Some(p) = &first { b.set_group(Some(p)); } else { first = Some(b.clone()); } b.set_active(i == sel);
        let f = f.clone(); b.connect_toggled(move |b| { if b.is_active() && ready() { f(i); } }); row.append(&b);
    }
    let r = adw::PreferencesRow::builder().title(title).activatable(false).child(&row).build(); w(&r)
}
