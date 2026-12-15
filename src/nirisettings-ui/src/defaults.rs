//! A small "reset to default" button on every setting row.
//! The default of a row is what it shows when its page is built against the shipped config files (a scratch HOME), so the pages stay the single source of truth.
use crate::util::*;
use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use adw::prelude::*;
use std::collections::HashMap;

/// config files this app edits, with the shipped copy (None = the program's own built-in default is "no file")
pub fn shipped() -> Vec<(String, &'static str)> {
    let f = |p: &str| format!("{}/.config/{p}", home());
    vec![(cfg(), include_str!("../../../config/niri/config.kdl")), (bar_cfg(), include_str!("../../../config/waybar/config.jsonc")), (bar_css(), include_str!("../../../config/waybar/style.css")),
         (f("fuzzel/fuzzel.ini"), include_str!("../../../config/fuzzel/fuzzel.ini")), (f("fuzzel/fuzzel_theme.ini"), include_str!("../../../config/fuzzel/fuzzel_theme.ini"))]
}
#[derive(Clone, Copy)]
enum Val { On(bool), Num(f64), Pick(u32) }
fn same(a: Val, b: Val) -> bool { match (a, b) { (Val::On(x), Val::On(y)) => x == y, (Val::Num(x), Val::Num(y)) => (x - y).abs() < 1e-6, (Val::Pick(x), Val::Pick(y)) => x == y, _ => true } }
fn scale_of(w: &gtk::Widget) -> Option<gtk::Scale> { if let Some(s) = w.downcast_ref::<gtk::Scale>() { return Some(s.clone()); } let mut c = w.first_child(); while let Some(x) = c { if let Some(s) = scale_of(&x) { return Some(s); } c = x.next_sibling(); } None }
fn rows(w: &gtk::Widget, out: &mut Vec<adw::PreferencesRow>) { if let Some(r) = w.downcast_ref::<adw::PreferencesRow>() { out.push(r.clone()); } let mut c = w.first_child(); while let Some(x) = c { rows(&x, out); c = x.next_sibling(); } }
fn id(r: &adw::PreferencesRow) -> String { format!("{}|{}", r.title(), r.downcast_ref::<adw::ActionRow>().and_then(|a| a.subtitle()).unwrap_or_default()) }
fn read_val(r: &adw::PreferencesRow) -> Option<Val> {
    if let Some(s) = r.downcast_ref::<adw::SpinRow>() { return Some(Val::Num(s.value())); }
    if let Some(s) = r.downcast_ref::<adw::SwitchRow>() { return Some(Val::On(s.is_active())); }
    if let Some(s) = r.downcast_ref::<adw::ComboRow>() { return Some(Val::Pick(s.selected())); }
    if r.downcast_ref::<adw::ActionRow>().is_some() { return scale_of(r.upcast_ref()).map(|s| Val::Num(s.value())); } None
}
fn write_val(r: &adw::PreferencesRow, v: Val) {
    match v {
        Val::On(b) => if let Some(s) = r.downcast_ref::<adw::SwitchRow>() { s.set_active(b) },
        Val::Pick(i) => if let Some(s) = r.downcast_ref::<adw::ComboRow>() { s.set_selected(i) },
        Val::Num(n) => if let Some(s) = r.downcast_ref::<adw::SpinRow>() { s.set_value(n) } else if let Some(s) = scale_of(r.upcast_ref()) { s.set_value(n) },
    }
}
/// build the page against shipped defaults and note the value of each row
fn capture(build: fn() -> gtk::Widget) -> HashMap<String, Vec<Val>> {
    let real = home(); let tmp = format!("{real}/.cache/niri-rust/defaults-home");
    for (p, t) in shipped() { let d = p.replacen(&real, &tmp, 1); if let Some(dir) = std::path::Path::new(&d).parent() { let _ = std::fs::create_dir_all(dir); } let _ = std::fs::write(d, t); }
    std::env::set_var("HOME", &tmp); QUIET.with(|q| q.set(true));
    let pg = build(); let mut rs = vec![]; rows(&pg, &mut rs); let mut m: HashMap<String, Vec<Val>> = HashMap::new();
    for r in &rs { if let Some(v) = read_val(r) { m.entry(id(r)).or_default().push(v); } }
    QUIET.with(|q| q.set(false)); std::env::set_var("HOME", &real); m
}
fn reset_button(r: &adw::PreferencesRow, d: Val) {
    let b = gtk::Button::builder().icon_name("edit-undo-symbolic").tooltip_text("Reset to default").valign(gtk::Align::Center).build(); b.add_css_class("flat"); b.add_css_class("circular");
    let ar = r.downcast_ref::<adw::ActionRow>().unwrap(); ar.add_suffix(&b);
    let sync = { let (r, b) = (r.clone(), b.clone()); move || b.set_visible(read_val(&r).map(|c| !same(c, d)).unwrap_or(false)) }; sync();
    { let (r2, s) = (r.clone(), sync.clone()); b.connect_clicked(move |_| write_val(&r2, d)); let _ = s; }
    if let Some(s) = r.downcast_ref::<adw::SpinRow>() { let s2 = sync.clone(); s.connect_value_notify(move |_| s2()); }
    else if let Some(s) = r.downcast_ref::<adw::SwitchRow>() { let s2 = sync.clone(); s.connect_active_notify(move |_| s2()); }
    else if let Some(s) = r.downcast_ref::<adw::ComboRow>() { let s2 = sync.clone(); s.connect_selected_notify(move |_| s2()); }
    else if let Some(s) = scale_of(r.upcast_ref()) { let s2 = sync.clone(); s.connect_value_changed(move |_| s2()); }
}
/// build a settings page and give each of its rows a reset button
pub fn build(build: fn() -> gtk::Widget) -> gtk::Widget {
    let d = capture(build); let pg = build(); let mut rs = vec![]; rows(&pg, &mut rs); let mut seen: HashMap<String, usize> = HashMap::new();
    for r in &rs { let Some(_) = read_val(r) else { continue }; let k = id(r); let n = seen.entry(k.clone()).or_insert(0); let i = *n; *n += 1; if let Some(v) = d.get(&k).and_then(|v| v.get(i)) { reset_button(r, *v); } }
    pg
}
