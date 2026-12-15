//! Dock settings (the dock itself is the rsdock program; it re-reads settings.json every second).
use crate::pages4::Live;
use crate::util::*;
use adw::prelude::*;
use gtk::gio;
use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use std::rc::Rc;

fn dock() -> serde_json::Value { json_file(&app_file())["dock"].clone() }
fn dock_set(k: &str, v: serde_json::Value) { let mut d = dock(); if !d.is_object() { d = serde_json::json!({}); } d[k] = v; json_set(&app_file(), "dock", d); }
fn pins() -> Vec<String> {
    dock()["pinned"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_else(|| ["brave-browser.desktop", "Alacritty.desktop", "kitty.desktop", "thunar.desktop", "org.gnome.Nautilus.desktop", "nirirust.desktop"].iter().filter(|id| gio_unix::DesktopAppInfo::new(id).is_some()).map(|s| s.to_string()).collect())
}
fn name_of(id: &str) -> (String, Option<gio::Icon>) { match gio_unix::DesktopAppInfo::new(id) { Some(d) => (d.name().to_string(), d.icon()), None => (id.to_string(), None) } }
fn refresh(live: Rc<Live>) {
    let list = pins(); let n = list.len();
    let rows = list.into_iter().enumerate().map(|(i, id)| { let (name, icon) = name_of(&id); let r = ar(&gtk::glib::markup_escape_text(&name), Some(&id));
        if let Some(ic) = icon { let img = gtk::Image::from_gicon(&ic); img.set_pixel_size(32); r.add_prefix(&img); }
        let mk = |icon: &str, tip: &str| { let b = gtk::Button::builder().icon_name(icon).tooltip_text(tip).valign(gtk::Align::Center).build(); b.add_css_class("flat"); b };
        let (up, down, rm) = (mk("go-up-symbolic", "Move earlier"), mk("go-down-symbolic", "Move later"), mk("user-trash-symbolic", "Remove"));
        up.set_sensitive(i > 0); down.set_sensitive(i + 1 < n);
        let act = |f: Rc<dyn Fn(&mut Vec<String>)>, live: Rc<Live>| move |_: &gtk::Button| { let mut p = pins(); f(&mut p); dock_set("pinned", serde_json::json!(p)); refresh(live.clone()); };
        up.connect_clicked(act(Rc::new(move |p| p.swap(i, i - 1)), live.clone())); down.connect_clicked(act(Rc::new(move |p| p.swap(i, i + 1)), live.clone())); rm.connect_clicked(act(Rc::new(move |p| { p.remove(i); }), live.clone()));
        r.add_suffix(&up); r.add_suffix(&down); r.add_suffix(&rm); w(&r) }).collect();
    live.set(rows);
}
pub fn dock_page() -> gtk::Widget {
    let d = dock(); let flag = |k: &str, def: bool| d[k].as_bool().unwrap_or(def); let num = |k: &str, def: f64| d[k].as_f64().unwrap_or(def);
    let on = switch_row("Show the dock", Some("Pinned apps and running windows"), flag("enabled", true), |on| { dock_set("enabled", serde_json::json!(on)); if on { spawn(&["rsdock"]); } toast("Saved"); });
    let positions = ["bottom", "left", "right"]; let pos = combo_row("Position", None, &["Bottom", "Left", "Right"], positions.iter().position(|p| Some(*p) == d["position"].as_str()).unwrap_or(0) as u32, move |i| { dock_set("position", serde_json::json!(positions[i as usize])); toast("Saved"); });
    let size = spin_row("Icon size", Some("In pixels"), 24.0, 96.0, 2.0, 0, num("size", 44.0), |v| { dock_set("size", serde_json::json!(v as i64)); toast("Saved"); });
    let rad = spin_row("Corner roundness", None, 0.0, 40.0, 1.0, 0, num("radius", 22.0), |v| { dock_set("radius", serde_json::json!(v as i64)); crate::pages1::glass_refresh(); toast("Saved"); });
    let op = scale_row("Opacity", None, 30.0, 100.0, 5.0, (num("opacity", 0.85) * 100.0).round(), |v| { dock_set("opacity", serde_json::json!(v / 100.0)); toast("Saved"); });
    let sk = ["floating", "panel", "minimal", "tiles"]; let style = crate::previews::style_picker("Dock style", &["Floating", "Panel", "Minimal", "Tiles"], sk.iter().position(|p| Some(*p) == d["style"].as_str()).unwrap_or(0), crate::previews::dock, move |i| { dock_set("style", serde_json::json!(sk[i])); crate::pages1::glass_refresh(); toast("Saved"); });
    let lk = ["above", "below"]; let layer = crate::previews::style_picker("Layer", &["Above windows", "Below windows"], lk.iter().position(|p| Some(*p) == d["layer"].as_str()).unwrap_or(0), crate::previews::dock_layer, move |i| { dock_set("layer", serde_json::json!(lk[i])); toast("Saved"); });
    let hk = ["never", "smart", "always"]; let hide = crate::previews::style_picker("Visibility", &["Always visible", "Smart hide", "Auto hide"], hk.iter().position(|p| Some(*p) == d["hide"].as_str()).unwrap_or(0), crate::previews::dock_hide, move |i| { dock_set("hide", serde_json::json!(hk[i])); toast("Saved"); });
    let lo = ["off", "start", "end"]; let launch = combo_row("App launcher button", Some("A grid button that opens the app launcher. Start is the left end (top on a side dock)"), &["Hidden", "Start", "End"], lo.iter().position(|p| Some(*p) == d["launcher"].as_str()).unwrap_or(1) as u32, move |i| { dock_set("launcher", serde_json::json!(lo[i as usize])); toast("Saved"); });
    let mag = switch_row("Magnify on hover", Some("Icons grow under the pointer (not in Panel style)"), flag("magnify", true), |on| { dock_set("magnify", serde_json::json!(on)); toast("Saved"); });
    let run = switch_row("Show running apps", Some("Apps that are open but not pinned"), flag("show_running", true), |on| { dock_set("show_running", serde_json::json!(on)); toast("Saved"); });
    let res = switch_row("Reserve space", Some("Windows stop above the dock instead of going under it"), flag("reserve", false), |on| { dock_set("reserve", serde_json::json!(on)); toast("Saved"); });
    let live = Live::new("Pinned apps", Some("Right-click an icon in the dock to pin or unpin it too")); refresh(live.clone());
    let apps: Vec<gio::AppInfo> = { let mut a: Vec<gio::AppInfo> = gio::AppInfo::all().into_iter().filter(|a| a.should_show() && a.id().is_some()).collect(); a.sort_by_key(|a| a.name().to_lowercase()); a };
    let mut labels = vec!["Choose an app to add…".to_string()]; labels.extend(apps.iter().map(|a| a.name().to_string())); let l: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
    let l2 = live.clone(); let add = combo_row("Add an app", None, &l, 0, move |i| { if i == 0 { return; } let id = apps[i as usize - 1].id().unwrap().to_string(); let mut p = pins(); if !p.contains(&id) { p.push(id); } dock_set("pinned", serde_json::json!(p)); refresh(l2.clone()); });
    page(&[group("Style", Some("Panel spans the whole edge, Minimal shows only the icons, Tiles highlight open apps"), &[&style]), group("Dock", None, &[&w(&on), &w(&pos), &w(&launch), &w(&res)]), group("Layer", Some("Below windows: windows cover the dock, you see it on an empty desktop"), &[&layer]), group("Visibility", Some("Smart hide slides the dock away while a window is in its way; auto hide whenever the pointer is elsewhere. Touch the screen edge to bring it back"), &[&hide]), group("Look", None, &[&w(&size), &w(&rad), &w(&op), &w(&mag), &w(&run)]), live.grp.clone(), group("", None, &[&w(&add)])])
}
