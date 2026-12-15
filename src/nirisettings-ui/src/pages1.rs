use crate::util::*;
use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use adw::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use crate::pages3;

// ---------- Appearance ----------
const ACCENTS: [(&str, &str, &str); 8] = [("Purple", "#6750a4", "purple"), ("Blue", "#1a73e8", "blue"), ("Teal", "#00796b", "teal"), ("Green", "#2e7d32", "green"),
    ("Amber", "#b26a00", "yellow"), ("Orange", "#d9622b", "orange"), ("Rose", "#c2185b", "pink"), ("Graphite", "#5f6368", "slate")];
/// Push the chosen scheme + accent to every surface: this app, niri's focus ring, the bar, GTK apps and the terminals.
/// Material You accent of the current wallpaper (matugen, tonal-spot unless another palette is chosen)
pub fn wallpaper_accent() -> Option<String> {
    let img = re(r#"spawn-at-startup "swaybg" "-i" "([^"]*)""#).captures(&read()).map(|m| m[1].to_string())?;
    let cfg = format!("{}/.cache/niri-rust/matugen.toml", home()); write_file(&cfg, "[config]\n[templates]\n");
    let var = json_file(&app_file())["theme_variant"].as_str().unwrap_or("scheme-tonal-spot").to_string();
    let out = std::process::Command::new("matugen").args(["-c", &cfg, "image", &img, "--dry-run", "-j", "hex", "--source-color-index", "0", "-t", &var]).output().ok()?;
    let j: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?; j["colors"]["primary"]["light"]["color"].as_str().map(String::from)
}
pub fn apply_theme() {
    if json_file(&app_file())["theme_wall"].as_bool().unwrap_or(false) { if let Some(a) = wallpaper_accent() { json_set(&app_file(), "accent", serde_json::json!(a)); } }
    let (light, acc) = (is_light(), accent()); let accl = if light { acc.clone() } else { mix(&acc, "#ffffff", 0.6) };
    json_set(&app_file(), "surf", serde_json::json!({"light": surf_rgb(&acc, true), "dark": surf_rgb(&acc, false)})); // read by the bar, popups, dock, launcher and control center
    gtk_css(&acc, light); crate::apply_scheme(light);
    run(&["gsettings", "set", "org.gnome.desktop.interface", "color-scheme", if light { "prefer-light" } else { "prefer-dark" }]);
    if let Some((_, _, g)) = ACCENTS.iter().find(|a| a.1 == acc) { run(&["gsettings", "set", "org.gnome.desktop.interface", "accent-color", g]); }
    set_block_str("focus-ring", "active-color", &accl); set_block_str("highlight", "active-color", &accl);
    let css = bar_css(); let t = rd(&css);
    if !t.is_empty() { let t = re(r"(@define-color primary )#[0-9a-fA-F]{6}").replace(&t, |c: &regex::Captures| format!("{}{}", &c[1], accl)).into_owned();
        let t = re(r"(/\* ws: [^*]*color=)#[0-9a-fA-F]{6}").replace(&t, |c: &regex::Captures| format!("{}{}", &c[1], accl)).into_owned();
        let t = re(r"(#workspaces button\.active, #workspaces button\.focused \{ color: )#[0-9a-fA-F]{6}").replace(&t, |c: &regex::Captures| format!("{}{}", &c[1], accl)).into_owned(); write_file(&css, &t); }
    pages3::bar_theme_write(); glass_refresh(); crate::pages5::lock_write();
    if json_file(&app_file())["term_sync"].as_bool().unwrap_or(true) { terminal_theme(light, &acc, &accl); }
}
/// Material palette for every GTK app: a managed block in the user gtk.css of GTK 3 and 4
fn gtk_css(acc: &str, light: bool) {
    let block = format!("/* niriel-begin */\n{}\n/* niriel-end */", gtk_palette(acc, light));
    for v in ["gtk-4.0", "gtk-3.0"] { let d = format!("{}/.config/{v}", home()); let _ = std::fs::create_dir_all(&d); let f = format!("{d}/gtk.css"); let t = rd(&f);
        let t = match (t.find("/* niriel-begin */"), t.find("/* niriel-end */")) { (Some(a), Some(b)) if b > a => format!("{}{}{}", &t[..a], block, &t[b + "/* niriel-end */".len()..]), _ => format!("{t}\n{block}\n") }; write_file(&f, &t); }
}
fn terminal_theme(light: bool, acc: &str, accl: &str) {
    let (bg, fg, sel) = if light { (mix("#fef7ff", acc, 0.04), "#1d1b20", mix(acc, "#ffffff", 0.75)) } else { (mix("#141218", acc, 0.05), "#e6e0e9", mix(acc, "#141218", 0.55)) };
    let ansi: [&str; 16] = if light { ["#1d1b20", "#b3261e", "#2e7d32", "#8a5100", "#1a56c4", "#8e24aa", "#00796b", "#49454f", "#79747e", "#dc362e", "#388e3c", "#b26a00", "#1a73e8", "#ab47bc", "#00897b", "#1d1b20"] }
        else { ["#2b2930", "#f2b8b5", "#a8d5a2", "#f5d58a", "#a8c7fa", "#d0bcff", "#8fd5c9", "#cac4d0", "#49454f", "#f2b8b5", "#a8d5a2", "#f5d58a", "#a8c7fa", "#efb8c8", "#8fd5c9", "#e6e0e9"] };
    let h = home(); let names = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
    // kitty: included last in kitty.conf, so it wins over earlier theme files
    let mut k = format!("background {bg}\nforeground {fg}\ncursor {accl}\nselection_background {sel}\nselection_foreground {fg}\nurl_color {accl}\n"); for (i, c) in ansi.iter().enumerate() { k += &format!("color{i} {c}\n"); }
    let kd = format!("{h}/.config/kitty"); if std::path::Path::new(&kd).exists() { write_file(&format!("{kd}/niri-rust.conf"), &k); let kc = format!("{kd}/kitty.conf"); let t = rd(&kc); if !t.contains("niri-rust.conf") { write_file(&kc, &format!("{}\ninclude niri-rust.conf\n", t.trim_end())); } }
    // alacritty: add as the last import
    let ad = format!("{h}/.config/alacritty"); if std::path::Path::new(&ad).exists() {
        let mut a = format!("[colors.primary]\nbackground = \"{bg}\"\nforeground = \"{fg}\"\n[colors.cursor]\ncursor = \"{accl}\"\ntext = \"{bg}\"\n[colors.selection]\nbackground = \"{sel}\"\ntext = \"{fg}\"\n[colors.normal]\n");
        for (i, n) in names.iter().enumerate() { a += &format!("{n} = \"{}\"\n", ansi[i]); } a += "[colors.bright]\n"; for (i, n) in names.iter().enumerate() { a += &format!("{n} = \"{}\"\n", ansi[i + 8]); }
        write_file(&format!("{ad}/themes/niri-rust.toml"), &a); let ac = format!("{ad}/alacritty.toml"); let t = rd(&ac);
        if !t.contains("niri-rust.toml") { if let Some(i) = t.find("import = [") { let j = t[i..].find(']').map(|x| i + x).unwrap_or(t.len()); write_file(&ac, &format!("{}  \"~/.config/alacritty/themes/niri-rust.toml\",\n{}", &t[..j], &t[j..])); } }
    }
}
const THEMES: [(&str, &str); 24] = [("Baseline", "#6750a4"), ("Ocean", "#1a73e8"), ("Lagoon", "#00796b"), ("Forest", "#2e7d32"), ("Meadow", "#5b7f00"), ("Sand", "#8d6e00"), ("Sunset", "#d9622b"), ("Cherry", "#b3261e"),
    ("Rose", "#c2185b"), ("Orchid", "#9c27b0"), ("Midnight", "#3949ab"), ("Graphite", "#5f6368"),
    ("Teal", "#006874"), ("Mint", "#1b8a5a"), ("Lime", "#7c8b00"), ("Amber", "#c77700"), ("Coral", "#e0533d"), ("Ruby", "#9b1b30"), ("Magenta", "#a0128a"), ("Lavender", "#7e57c2"), ("Indigo", "#303f9f"), ("Sky", "#0288d1"), ("Slate", "#546e7a"), ("Mocha", "#795548")];
const VARIANTS: [(&str, &str); 5] = [("scheme-tonal-spot", "Tonal spot"), ("scheme-vibrant", "Vibrant"), ("scheme-expressive", "Expressive"), ("scheme-fidelity", "Fidelity"), ("scheme-monochrome", "Monochrome")];
/// Material-style themes: ready palettes, or colours taken from the wallpaper (follows it each time the wallpaper changes)
fn theme_groups() -> Vec<adw::PreferencesGroup> {
    let st = json_file(&app_file()); let (light, cur) = (is_light(), accent()); let follow = st["theme_wall"].as_bool().unwrap_or(false);
    let labels: Vec<&str> = THEMES.iter().map(|t| t.0).collect();
    let sel = if follow { usize::MAX } else { THEMES.iter().position(|t| t.1 == cur).unwrap_or(usize::MAX) };
    let pick = crate::previews::style_picker_with("Palette", &labels, sel, move |i| crate::previews::theme_card(THEMES[i].1, light), |i| { json_set(&app_file(), "theme_wall", serde_json::json!(false)); json_set(&app_file(), "accent", serde_json::json!(THEMES[i].1)); apply_theme(); toast("Saved"); });
    let vi = VARIANTS.iter().position(|v| Some(v.0) == st["theme_variant"].as_str()).unwrap_or(0) as u32;
    let var = combo_row("Palette style", Some("How the wallpaper colour is turned into a palette"), &VARIANTS.map(|v| v.1), vi, |i| { json_set(&app_file(), "theme_variant", serde_json::json!(VARIANTS[i as usize].0)); if json_file(&app_file())["theme_wall"].as_bool().unwrap_or(false) { apply_theme(); } toast("Saved"); });
    let wall = switch_row("Follow the wallpaper", Some("Takes the accent from the current wallpaper (Material You, needs matugen) and updates it when you change the wallpaper"), follow, |on| {
        json_set(&app_file(), "theme_wall", serde_json::json!(on)); if on { if wallpaper_accent().is_none() { toast("Could not read the wallpaper (is matugen installed?)"); } } apply_theme(); toast("Saved"); });
    vec![group("Material theme", Some("Ready palettes: light or dark follows the choice above"), &[&pick]), group("Wallpaper colours", None, &[&w(&wall), &w(&var)])]
}
/// Animation presets: (id, label, spring damping, stiffness, open/close ms, easing curve). "default" leaves niri's own.
pub const ANIMS: [(&str, &str, f64, f64, u32, &str); 6] = [("default", "Default", 1.0, 800.0, 150, "ease-out-expo"), ("snappy", "Snappy", 1.0, 1400.0, 110, "ease-out-cubic"), ("smooth", "Smooth", 1.0, 600.0, 220, "ease-out-cubic"),
    ("bouncy", "Bouncy", 0.55, 700.0, 240, "ease-out-expo"), ("gentle", "Gentle", 1.0, 260.0, 380, "ease-out-expo"), ("minimal", "Minimal", 1.0, 3000.0, 80, "ease-out-quad")];
const AB: &str = "    // >>> niriel animations";
const AE: &str = "    // <<< niriel animations";
fn anim_write(i: usize) {
    let (_, _, d, k, ms, curve) = ANIMS[i];
    let sp = |n: &str| format!("        {n} {{ spring damping-ratio={d} stiffness={k} epsilon=0.0001; }}\n");
    let ea = |n: &str, m: u32| format!("        {n} {{ duration-ms {m}; curve \"{curve}\"; }}\n");
    let body = if i == 0 { String::new() } else { format!("{AB}\n{}{}{}{}{}{}{AE}\n", sp("horizontal-view-movement"), sp("window-movement"), sp("workspace-switch"), sp("window-resize"), ea("window-open", ms), ea("window-close", ms * 3 / 4)).replace("        ", "    ") };
    edit(|t| { let t = re(&format!(r"(?s)\n?{}.*?{}\n", esc(AB), esc(AE))).replace(t, "\n").into_owned();
        if body.is_empty() { t } else { rep(&t, &re(r"(?m)^animations \{\n"), |m| format!("{}{}", &m[0], body)) } });
}
fn anim_cur() -> usize { let t = read(); if !t.contains(AB) { return 0; } let m = re(r"horizontal-view-movement \{ spring damping-ratio=([\d.]+) stiffness=([\d.]+)").captures(&t);
    ANIMS.iter().position(|a| m.as_ref().map(|m| m[1].parse::<f64>().ok() == Some(a.2) && m[2].parse::<f64>().ok() == Some(a.3)).unwrap_or(false)).unwrap_or(0) }
pub fn anim_group() -> adw::PreferencesGroup {
    let l: Vec<&str> = ANIMS.iter().map(|a| a.1).collect();
    group("Animation style", Some("The curve shows how fast a window or workspace settles: steep means snappy, a wobble means bounce"), &[&crate::previews::style_picker("Style", &l, anim_cur(), crate::previews::anim, |i| anim_write(i))])
}
fn accent_group() -> adw::PreferencesGroup {
    let flow = gtk::FlowBox::builder().max_children_per_line(8).min_children_per_line(4).selection_mode(gtk::SelectionMode::None).column_spacing(10).row_spacing(10).margin_top(10).margin_bottom(10).margin_start(10).margin_end(10).homogeneous(true).build();
    let cur = accent(); let first: Rc<RefCell<Option<gtk::ToggleButton>>> = Rc::new(RefCell::new(None)); let all: Rc<RefCell<Vec<(String, gtk::ToggleButton)>>> = Rc::new(RefCell::new(vec![]));
    for (name, hex, _) in ACCENTS {
        let b = gtk::ToggleButton::builder().tooltip_text(name).halign(gtk::Align::Center).build(); b.add_css_class("swatch");
        let p = gtk::CssProvider::new(); p.load_from_data(&format!("button {{ background: {hex}; }}")); b.style_context().add_provider(&p, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        b.set_active(cur == hex); all.borrow_mut().push((hex.to_string(), b.clone())); let _ = &first;
        let all2 = all.clone(); b.connect_clicked(move |b| { if !ready() { return; } for (h, o) in all2.borrow().iter() { o.set_active(o == b && !h.is_empty()); } json_set(&app_file(), "accent", serde_json::json!(hex)); apply_theme(); toast("Saved"); });
        flow.append(&b);
    }
    let r = adw::PreferencesRow::new(); r.set_activatable(false); r.set_child(Some(&flow));
    let custom = ar("Custom colour", Some("Any colour you like")); custom.add_suffix(&color_button(&cur, { let all = all.clone(); move |c| { for (_, o) in all.borrow().iter() { o.set_active(false); } json_set(&app_file(), "accent", serde_json::json!(c)); later("accent", 400, apply_theme); } }));
    let term = switch_row("Colour the terminals too", Some("Writes a theme for kitty and alacritty"), json_file(&app_file())["term_sync"].as_bool().unwrap_or(true), |on| { json_set(&app_file(), "term_sync", serde_json::json!(on)); if on { apply_theme(); } });
    group("Accent colour", None, &[&w(&r), &w(&custom), &w(&term)])
}
pub fn appearance() -> gtk::Widget {
    let ring = color_button(&block_value("focus-ring", "active-color").unwrap_or("#d0bcff".into()), |c| { later("ringcolor", 300, move || set_block_str("focus-ring", "active-color", &c)); });
    let ring_row = ar("Focus ring colour", Some("Outline colour of the active window")); ring_row.add_suffix(&ring);
    let num_re = |p: &'static str, d: i64| -> f64 { re(p).captures(&read()).and_then(|c| c[1].parse::<f64>().ok()).unwrap_or(d as f64) };
    let gaps = spin_row("Gaps", Some("Space between windows, in pixels"), 0.0, 40.0, 1.0, 0, num_re(r"(?m)^[ \t]*gaps (\d+)", 12), |v| set_num(r"(?m)^([ \t]*gaps )\d+", v));
    let rad = spin_row("Rounded corners", Some("Corner radius of every window"), 0.0, 30.0, 1.0, 0, num_re(r"geometry-corner-radius (\d+)", 12), |v| set_num(r"(geometry-corner-radius )\d+", v));
    let flag = |name: &'static str, f: &'static str| flag_state(name, f);
    let mut gs = vec![group("Theme", Some("Applies to this app, the bar, launcher, control center, GTK apps and terminals"), &[&scheme_picker()])];
    gs.extend(theme_groups()); gs.push(accent_group()); gs.extend([
        group("Windows", Some("How windows are laid out and drawn"), &[&w(&gaps), &w(&rad)]),
        group("Highlights", Some("How the focused window is marked"), &[
            &w(&switch_row("Focus ring", Some("Coloured outline around the active window"), !flag("focus-ring", "off"), |on| set_flag("focus-ring", "off", !on))), &w(&ring_row),
            &w(&switch_row("Window border", Some("Always-visible border on every window"), !flag("border", "off"), |on| set_flag("border", "off", !on))),
            &w(&switch_row("Shadows", Some("Soft drop shadow behind windows"), flag("shadow", "on"), |on| set_flag("shadow", "on", on)))]),
        group("Motion", None, &[&w(&switch_row("Animations", Some("Smooth window and workspace transitions"), !flag("animations", "off"), |on| set_flag("animations", "off", !on)))])]);
    page(&gs)
}
fn flag_state(name: &str, flag: &str) -> bool { let t = read(); block(&t, name).map(|(s, e)| re(&format!(r"(?m)^[ \t]*{}[ \t]*$", esc(flag))).is_match(&t[s..e])).unwrap_or(false) }
fn set_flag(name: &str, flag: &str, on: bool) {
    let (name, flag) = (name.to_string(), flag.to_string());
    edit(move |t| { let Some((s, e)) = block(t, &name) else { return t.to_string() }; let r = re(&format!(r"(?m)^([ \t]*)(//[ \t]*)?{}[ \t]*$", esc(&flag)));
        format!("{}{}{}", &t[..s], rep(&t[s..e], &r, |m| format!("{}{}{}", &m[1], if on { "" } else { "// " }, flag)), &t[e..]) });
}
fn set_num(pattern: &str, v: f64) { let r = re(pattern); edit(move |t| rep(t, &r, |m| format!("{}{}", &m[1], v as i64))); }
fn block_value(name: &str, key: &str) -> Option<String> { let t = read(); let (s, e) = block(&t, name)?; re(&format!(r#"(?m)^[ \t]*{} "([^"]*)""#, esc(key))).captures(&t[s..e]).map(|m| m[1].to_string()) }
fn set_block_str(name: &str, key: &str, val: &str) {
    let (name, key, val) = (name.to_string(), key.to_string(), val.to_string());
    edit(move |t| { let Some((s, e)) = block(t, &name) else { return t.to_string() }; let r = re(&format!(r#"(?m)(^[ \t]*{} ")[^"]*"#, esc(&key))); format!("{}{}{}", &t[..s], rep(&t[s..e], &r, |m| format!("{}{}", &m[1], val)), &t[e..]) });
}

// ---------- Layout ----------
pub fn layout_page() -> gtk::Widget {
    const L: &[&str] = &["layout"];
    let widths = [("One third", "0.33333"), ("Half", "0.5"), ("Two thirds", "0.66667"), ("Full width", "1.0")];
    let cur = re(r"default-column-width \{[ \t]*proportion ([\d.]+)").captures(&read()).and_then(|c| c[1].parse::<f64>().ok());
    let idx = widths.iter().position(|w| cur.map(|c| (w.1.parse::<f64>().unwrap() - c).abs() < 0.01).unwrap_or(false)).unwrap_or(1) as u32;
    let dw = crate::previews::style_picker("New window width", &widths.iter().map(|w| w.0).collect::<Vec<_>>(), idx as usize, crate::previews::win_width, move |i| { let p = widths[i].1; edit(|t| rep(t, &re(r"default-column-width \{[^}]*\}"), |_| format!("default-column-width {{ proportion {p}; }}"))); });
    let cf_opts = ["never", "always", "on-overflow"]; let cf_cur = line_get(&["layout"], "center-focused-column").1.trim_matches('"').to_string();
    let cf = crate::previews::style_picker("Center the focused window", &["Never", "Always", "When it doesn't fit"], cf_opts.iter().position(|o| *o == cf_cur).unwrap_or(0), crate::previews::center_focus, move |i| { line_set(&["layout"], "center-focused-column", Some(&format!("\"{}\"", cf_opts[i])), true); });
    let m0 = line_get(&["layout", "struts"], "left").1.parse::<f64>().unwrap_or(0.0);
    let margin = spin_row("Outer margin", Some("Extra space around all windows, in pixels"), 0.0, 100.0, 1.0, 0, m0, |v| { for k in ["left", "right", "top", "bottom"] { line_set(&["layout", "struts"], k, Some(&(v as i64).to_string()), true); } });
    page(&[
        group("New window width", Some("How wide a window opens"), &[&dw]), group("Focused window", Some("Keep the active column in the middle"), &[&cf]), group("Windows", None, &[
            &line_switch("Center a single window", Some("A lone window sits in the middle of the screen"), L, "always-center-single-column", None),
            &line_switch("Empty workspace above the first", None, L, "empty-workspace-above-first", None)]),
        group("Spacing", None, &[&w(&margin), &line_spin("Focus ring width", Some("In pixels"), &["layout", "focus-ring"], "width", 0.0, 12.0, 1.0, 2.0, 0), &line_spin("Border width", Some("In pixels"), &["layout", "border"], "width", 0.0, 12.0, 1.0, 4.0, 0)]),
        group("Shadows", Some("Visible when shadows are on (Appearance)"), &[&line_spin("Softness", Some("How blurred the shadow is"), &["layout", "shadow"], "softness", 0.0, 100.0, 1.0, 30.0, 0), &line_spin("Spread", Some("How far the shadow reaches"), &["layout", "shadow"], "spread", 0.0, 40.0, 1.0, 5.0, 0)])])
}

// ---------- Glass ----------
const GB: &str = "// >>> nirisettings glass (managed block, edit in the app)";
const GE: &str = "// <<< nirisettings glass";
const GKEYS: [&str; 12] = ["bar", "launcher", "popups", "notif", "windows", "strength", "noise", "sat", "osd", "cc", "dock", "desk"];
fn glass_read() -> Vec<i64> {
    let mut d = vec![1, 1, 1, 1, 0, 5, 2, 120, 1, 1, 1, 1];
    if let Some(m) = re(r"// glass: ([^\n]*)").captures(&read()) { let old = !m[1].contains("osd="); for kv in m[1].split_whitespace() { if let Some((k, v)) = kv.split_once('=') { if let (Some(i), Ok(n)) = (GKEYS.iter().position(|x| *x == k), v.parse()) { d[i] = n; } } } if old { d[3] = 1; } } // older files: notifications, OSD and control center join the glass
    d
}
pub fn glass_refresh() { glass_write(&glass_read()); }
fn glass_write(d: &[i64]) {
    let (passes, offset) = (1 + (d[5] + 1) / 3, ((1.0 + d[5] as f64 * 0.6) * 10.0).round() / 10.0);
    let mut body = format!("{GB}\n// glass: {}\nblur {{\n    passes {passes}\n    offset {offset}\n    noise {:.2}\n    saturation {:.2}\n}}\n", GKEYS.iter().zip(d).map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "), d[6] as f64 / 100.0, d[7] as f64 / 100.0);
    let ns: Vec<&str> = [(0, "waybar"), (1, "launcher"), (2, "wbpanel|wbpanel-display"), (3, "notifications"), (8, "osd"), (9, "controlcenter"), (10, "dock|dock-glass"), (11, "desktop-menu|desktop-widgets")].iter().filter(|(i, _)| d[*i] != 0 && !(*i == 0 && json_file(&app_file())["bar_style"].as_str() == Some("island"))).map(|(_, n)| *n).collect();
    if !ns.is_empty() { body += &format!("layer-rule {{\n    match namespace=\"^({})$\"\n    background-effect {{\n        blur true\n    }}\n}}\n", ns.join("|")); }
    // niri blurs the whole rectangle of a layer surface: tell it the corner radius so rounded cards don't get square blurred corners
    let rad = ini_get(&format!("{}/.config/fuzzel/fuzzel.ini", home()), "border", "radius", "18");
    body += &format!("layer-rule {{\n    match namespace=\"^(launcher|wbpanel-display)$\"\n    geometry-corner-radius {rad}\n}}\nlayer-rule {{\n    match namespace=\"^(notifications|osd)$\"\n    geometry-corner-radius 18\n}}\nlayer-rule {{\n    match namespace=\"^(controlcenter|wbpanel)$\"\n    geometry-corner-radius 24\n}}\n");
    body += "layer-rule {\n    match namespace=\"^desktop-widgets$\"\n    geometry-corner-radius 22\n}\nlayer-rule {\n    match namespace=\"^desktop-menu$\"\n    geometry-corner-radius 14\n}\n";
    { let st = json_file(&app_file()); let dk = &st["dock"]; let r = if dk["style"].as_str() == Some("panel") { 0 } else { dk["radius"].as_i64().unwrap_or(22) }; body += &format!("layer-rule {{\n    match namespace=\"^(dock|dock-glass)$\"\n    geometry-corner-radius {r}\n}}\n"); }
    if json_file(&app_file())["bar_style"].as_str() == Some("floating") { body += "layer-rule {\n    match namespace=\"^waybar$\"\n    geometry-corner-radius 18\n}\n"; }
    if d[4] != 0 { body += "window-rule {\n    background-effect {\n        blur true\n    }\n}\n"; }
    body += &format!("{GE}\n");
    edit(move |t| { let r = re(&format!(r"(?s){}.*?{}\n?", esc(GB), esc(GE))); format!("{}\n\n{}", r.replace(t, "").trim_end_matches('\n'), body) });
}
pub fn glass_page() -> gtk::Widget {
    let d = Rc::new(RefCell::new(glass_read())); if !read().contains(GB) { glass_write(&d.borrow()); }
    let upd = { let d = d.clone(); move |i: usize, v: i64| { if !ready() { return; } d.borrow_mut()[i] = v; let d = d.clone(); later("glass", 500, move || glass_write(&d.borrow())); } };
    let sw = |title: &str, sub: Option<&str>, i: usize| { let u = upd.clone(); w(&switch_row(title, sub, d.borrow()[i] != 0, move |on| u(i, on as i64))) };
    let sp = |title: &str, sub: &str, lo: f64, hi: f64, st: f64, i: usize| { let u = upd.clone(); let r = adw::SpinRow::with_range(lo, hi, st); r.set_title(title); r.set_subtitle(sub); r.set_value(d.borrow()[i] as f64); r.connect_value_notify(move |x| u(i, x.value() as i64)); w(&r) };
    let bar_a = (pages3::bar_alpha() * 100.0).round();
    let fz = format!("{}/.config/fuzzel/fuzzel_theme.ini", home()); let mako = format!("{}/.config/mako/config", home()); let wbp = format!("{}/.config/wbpanel/config.json", home());
    let fz_bg = ini_get(&fz, "colors", "background", "1e1e1ed9"); let fz_a = (i64::from_str_radix(fz_bg.get(6..8).unwrap_or("ff"), 16).unwrap_or(255) as f64 / 2.55).round();
    let mk_a = (json_file(&wbp)["notif_opacity"].as_f64().unwrap_or(0.9) * 100.0).round();
    let st0 = json_file(&app_file()); let pop_a = (st0["popup_opacity"].as_f64().or(json_file(&wbp)["opacity"].as_f64()).unwrap_or(0.88) * 100.0).round();
    let (osd_a, cc_a) = ((st0["osd_opacity"].as_f64().unwrap_or(mk_a / 100.0) * 100.0).round(), (st0["cc_opacity"].as_f64().unwrap_or(mk_a / 100.0) * 100.0).round());
    let (fz2, wbp2, wbp3) = (fz.clone(), wbp.clone(), wbp.clone());
    page(&[
        group("Frosted glass", Some("Blur the wallpaper and windows behind see-through surfaces. Only visible when opacity is below 100."), &[&sp("Blur strength", "Higher = frostier, a bit heavier on the GPU", 1.0, 10.0, 1.0, 5), &sp("Grain", "Fine noise that makes the glass look real, in %", 0.0, 10.0, 1.0, 6), &sp("Colour boost", "Saturation of what shows through, in %", 100.0, 200.0, 10.0, 7)]),
        group("Where to use it", None, &[&sw("Top bar", None, 0), &sw("App launcher", None, 1), &sw("Popups", Some("Wi-Fi, volume, calendar and other panels"), 2), &sw("Notifications", None, 3), &sw("On-screen display", Some("Volume, brightness and keyboard backlight popup"), 8), &sw("Control center", None, 9), &sw("Dock", Some("Needs the dock opacity below 100"), 10), &sw("Desktop menu and widget sheet", Some("The right-click menu and the Edit widgets panel on the desktop"), 11), &sw("Windows", Some("Blur behind transparent windows such as the terminal"), 4)]),
        group("Opacity", Some("100 = solid, lower = more see-through"), &[
            &w(&scale_row("Top bar", None, 20.0, 100.0, 5.0, bar_a, move |v| { json_set(&app_file(), "bar_alpha", serde_json::json!(v / 100.0)); pages3::bar_theme_write(); toast("Saved"); })),
            &w(&scale_row("App launcher", None, 20.0, 100.0, 5.0, fz_a, move |v| { let b = ini_get(&fz2, "colors", "background", "1e1e1ed9"); ini_set(&fz2, "colors", "background", &format!("{}{:02x}", &b[..6], (v * 2.55).round() as u8)); toast("Saved"); })),
            &w(&scale_row("Popups", Some("Wi-Fi, volume, display, calendar and the other bar popups"), 20.0, 100.0, 5.0, pop_a, move |v| { json_set(&wbp2, "opacity", serde_json::json!(v / 100.0)); json_set(&app_file(), "popup_opacity", serde_json::json!(v / 100.0)); toast("Saved"); })),
            &w(&scale_row("Notifications", None, 20.0, 100.0, 5.0, mk_a, move |v| { json_set(&wbp3, "notif_opacity", serde_json::json!(v / 100.0)); toast("Saved"); })),
            &w(&scale_row("On-screen display", None, 20.0, 100.0, 5.0, osd_a, |v| { json_set(&app_file(), "osd_opacity", serde_json::json!(v / 100.0)); toast("Saved"); })),
            &w(&scale_row("Control center", None, 20.0, 100.0, 5.0, cc_a, |v| { json_set(&app_file(), "cc_opacity", serde_json::json!(v / 100.0)); toast("Saved"); })),
            &w(&scale_row("Desktop menu and sheet", None, 20.0, 100.0, 5.0, (st0["desk_opacity"].as_f64().unwrap_or(0.82) * 100.0).round(), |v| { json_set(&app_file(), "desk_opacity", serde_json::json!(v / 100.0)); toast("Saved"); })),
            &w(&scale_row("Dock", None, 20.0, 100.0, 5.0, (st0["dock"]["opacity"].as_f64().unwrap_or(0.85) * 100.0).round(), |v| { let mut dk = json_file(&app_file())["dock"].clone(); if !dk.is_object() { dk = serde_json::json!({}); } dk["opacity"] = serde_json::json!(v / 100.0); json_set(&app_file(), "dock", dk); toast("Saved"); }))])])
}

// ---------- Mouse & keyboard ----------
pub fn input_page() -> gtk::Widget {
    const TP: &[&str] = &["input", "touchpad"]; const MS: &[&str] = &["input", "mouse"]; const KB: &[&str] = &["input", "keyboard"]; const XK: &[&str] = &["input", "keyboard", "xkb"]; const IN: &[&str] = &["input"]; const CU: &[&str] = &["cursor"];
    let acc = &["Adaptive", "Flat"];
    page(&[
        group("Touchpad", None, &[&line_switch("Tap to click", Some("Tap the touchpad instead of pressing it"), TP, "tap", None), &line_switch("Natural scrolling", Some("Content follows your fingers"), TP, "natural-scroll", None),
            &line_switch("Disable while typing", Some("Ignore the touchpad while keys are pressed"), TP, "dwt", None), &line_switch("Disable while typing and moving the trackpoint", None, TP, "dwtp", None),
            &line_switch("Tap and drag", Some("Tap, then drag to move things"), TP, "drag", Some("true")), &line_switch("Drag lock", Some("Keep dragging after lifting your finger briefly"), TP, "drag-lock", None),
            &line_switch("Middle-click emulation", Some("Press left and right together"), TP, "middle-emulation", None), &line_switch("Left-handed", Some("Swap the left and right buttons"), TP, "left-handed", None),
            &line_switch("Turn off with an external mouse", None, TP, "disabled-on-external-mouse", None),
            &line_spin("Pointer speed", Some("-1 slowest, +1 fastest"), TP, "accel-speed", -1.0, 1.0, 0.1, 0.0, 1),
            &line_combo("Acceleration", Some("Adaptive speeds up with movement; flat does not"), TP, "accel-profile", &["adaptive", "flat"], acc),
            &line_combo("Scrolling method", None, TP, "scroll-method", &["two-finger", "edge", "on-button-down", "no-scroll"], &["Two fingers", "Edge", "Button", "Off"]),
            &line_combo("Click method", Some("Where a press counts as left or right click"), TP, "click-method", &["button-areas", "clickfinger"], &["Corner areas", "Number of fingers"])]),
        group("Mouse", None, &[&line_switch("Natural scrolling", Some("Reverse the wheel direction"), MS, "natural-scroll", None), &line_switch("Left-handed", None, MS, "left-handed", None), &line_switch("Middle-click emulation", None, MS, "middle-emulation", None),
            &line_spin("Pointer speed", Some("-1 slowest, +1 fastest"), MS, "accel-speed", -1.0, 1.0, 0.1, 0.0, 1), &line_combo("Acceleration", None, MS, "accel-profile", &["adaptive", "flat"], acc)]),
        group("Keyboard", None, &[&entry_row("Layout (e.g. us, de, fr, or us,ru)", XK, "layout", "us"), &entry_row("Variant (e.g. dvorak, intl)", XK, "variant", ""), &entry_row("Extra options (e.g. caps:escape, ctrl:nocaps)", XK, "options", ""),
            &line_spin("Key repeat delay", Some("Milliseconds before a held key repeats"), KB, "repeat-delay", 100.0, 1000.0, 25.0, 600.0, 0), &line_spin("Key repeat speed", Some("Repeats per second"), KB, "repeat-rate", 5.0, 100.0, 1.0, 25.0, 0),
            &line_switch("Num Lock on startup", None, KB, "numlock", None)]),
        group("Pointer and focus", None, &[&line_switch("Focus follows mouse", Some("Hover a window to focus it"), IN, "focus-follows-mouse", Some("max-scroll-amount=\"0%\"")), &line_switch("Cursor jumps to focused window", None, IN, "warp-mouse-to-focus", None),
            &line_switch("Workspace back-and-forth", Some("Pressing the current workspace's key goes back to the previous one"), IN, "workspace-auto-back-and-forth", None), &line_switch("Hide cursor while typing", None, CU, "hide-when-typing", None),
            &line_spin("Cursor size", Some("In pixels"), CU, "xcursor-size", 16.0, 64.0, 2.0, 24.0, 0)])])
}

// ---------- Behavior ----------
pub fn behavior_page() -> gtk::Widget {
    let (lock, off) = re(r"swayidle -w timeout (\d+) swaylock timeout (\d+)").captures(&read()).map(|m| (m[1].parse::<i64>().unwrap() / 60, m[2].parse::<i64>().unwrap() / 60)).unwrap_or((5, 10));
    let st = Rc::new(RefCell::new((lock, off)));
    let upd = move |a: Option<i64>, b: Option<i64>| { { let mut s = st.borrow_mut(); if let Some(a) = a { s.0 = a; } if let Some(b) = b { s.1 = b; } } let s = st.borrow().clone(); later("idle", 800, move || set_idle(s.0, s.1)); };
    let u2 = upd.clone();
    let sdir = re(r#"(?m)^screenshot-path "([^"]*)/[^/"]*""#).captures(&read()).map(|m| m[1].to_string()).unwrap_or("~/Pictures/Screenshots".into());
    let se = adw::EntryRow::builder().title("Screenshot folder").build(); se.set_text(&sdir);
    se.connect_changed(|e| { if !ready() { return; } let t = e.text().to_string(); later("shot", 800, move || { edit(|c| rep(c, &re(r#"(?m)^(screenshot-path ")[^"]*?(/[^/"]*")"#), |m| format!("{}{}{}", &m[1], t.trim_end_matches('/'), &m[2]))); }); });
    page(&[
        anim_group(),
        group("Animations", Some("Window, workspace and overview motion in niri, plus the panels and menus of Niriel"), &[&inverse_switch("Animations", Some("Turn off for instant changes"), &["animations"], "off"),
            &line_spin("Animation speed", Some("1 = normal, higher is slower, lower is faster"), &["animations"], "slowdown", 0.2, 4.0, 0.1, 1.0, 1)]),
        group("Windows and apps", None, &[&w(&switch_row("Ask apps to skip their own title bars", Some("Apps draw cleaner, niri-style borders (restart apps to apply)"), top_get("prefer-no-csd").0, |on| { top_set("prefer-no-csd", None, on); })),
            &inverse_switch("Show shortcut hint at startup", Some("The 'Important hotkeys' pop-up"), &["hotkey-overlay"], "skip-at-startup"),
            &inverse_switch("Hot corner opens overview", Some("Move the mouse to the top-left corner"), &["gestures", "hot-corners"], "off"),
            &inverse_switch("Middle-click paste", Some("Paste the selected text with the middle button"), &["clipboard"], "disable-primary")]),
        group("Motion", None, &[&line_spin("Animation slowdown", Some("1 = normal, 2 = twice as slow, 0.5 = twice as fast"), &["animations"], "slowdown", 0.25, 4.0, 0.25, 1.0, 2), &line_spin("Overview zoom", Some("How small windows get in the overview"), &["overview"], "zoom", 0.2, 0.75, 0.05, 0.5, 2)]),
        group("Screen lock and sleep", Some("Uses swayidle"), &[&w(&spin_row("Lock the screen after", Some("Minutes without activity"), 1.0, 120.0, 1.0, 0, lock as f64, move |v| upd(Some(v as i64), None))), &w(&spin_row("Turn the screen off after", Some("Minutes without activity"), 1.0, 240.0, 1.0, 0, off as f64, move |v| u2(None, Some(v as i64))))]),
        group("Screenshots", Some("Print, Ctrl+Print and Alt+Print"), &[&w(&se)])])
}
fn set_idle(l: i64, o: i64) {
    if !edit(|t| rep(t, &re(r"swayidle -w timeout \d+ swaylock timeout \d+"), |_| format!("swayidle -w timeout {} swaylock timeout {}", l * 60, o * 60))) { return; }
    if let Some(m) = re(r#"spawn-sh-at-startup "(swayidle[^"]*)""#).captures(&read()) { run(&["pkill", "-x", "swayidle"]); spawn(&["sh", "-c", &m[1]]); }
}

// ---------- Startup apps ----------
const SB: &str = "// >>> nirisettings startup (apps added in the app)"; const SE: &str = "// <<< nirisettings startup";
pub fn startup_page() -> gtk::Widget {
    let pg = adw::PreferencesPage::new(); let holder: Rc<RefCell<Option<adw::PreferencesGroup>>> = Rc::new(RefCell::new(None));
    fn rebuild(pg: &adw::PreferencesPage, holder: &Rc<RefCell<Option<adw::PreferencesGroup>>>) {
        if let Some(g) = holder.borrow_mut().take() { pg.remove(&g); }
        let g = adw::PreferencesGroup::builder().title("Starts with niri").description("Switch an app off to stop it starting at login, without deleting it.").build(); let t = read();
        let (bs, be) = (t.find(SB), t.find(SE));
        for m in re(r"(?m)^(// \[off\] )?(spawn-at-startup|spawn-sh-at-startup)([^\n]*)$").captures_iter(&t) {
            let raw = m[0].to_string(); let on = m.get(1).is_none(); let args: Vec<String> = re(r#""([^"]*)""#).captures_iter(&m[3]).map(|c| c[1].to_string()).collect();
            let mine = matches!((bs, be), (Some(a), Some(b)) if a < m.get(0).unwrap().start() && m.get(0).unwrap().start() < b);
            let name = args.join(" "); let r = ar(&name.chars().take(80).collect::<String>(), Some(if mine { "Added by you" } else { "Part of your desktop" }));
            let sw = gtk::Switch::builder().active(on).valign(gtk::Align::Center).build(); let rawc = Rc::new(RefCell::new(raw.clone()));
            { let rawc = rawc.clone(); sw.connect_active_notify(move |s| { if !ready() { return; } let old = rawc.borrow().clone(); let bare = old.replace("// [off] ", ""); let new = if s.is_active() { bare } else { format!("// [off] {bare}") };
                edit(|t| t.replacen(&old, &new, 1)); *rawc.borrow_mut() = new; }); }
            r.add_suffix(&sw);
            if mine { let x = gtk::Button::builder().icon_name("user-trash-symbolic").valign(gtk::Align::Center).tooltip_text("Remove").build(); x.add_css_class("flat"); let (pg2, h2) = (pg.clone(), holder.clone());
                x.connect_clicked(move |_| { let old = rawc.borrow().clone(); edit(|t| t.replacen(&format!("{old}\n"), "", 1)); rebuild(&pg2, &h2); }); r.add_suffix(&x); }
            g.add(&r);
        }
        pg.add(&g); *holder.borrow_mut() = Some(g);
    }
    rebuild(&pg, &holder);
    let ent = adw::EntryRow::builder().title("Command to run at startup (e.g. blueman-applet)").show_apply_button(true).build();
    { let (pg2, h2) = (pg.clone(), holder.clone()); ent.connect_apply(move |e| { let cmd = e.text().trim().replace('"', "\\\""); if cmd.is_empty() { return; } let line = format!("spawn-sh-at-startup \"{cmd}\"");
        if edit(|t| { let t = if t.contains(SB) { t.to_string() } else { format!("{}\n\n{SB}\n{SE}\n", t.trim_end_matches('\n')) }; t.replacen(SE, &format!("{line}\n{SE}"), 1) }) { e.set_text(""); rebuild(&pg2, &h2); } }); }
    pg.add(&group("Add an app", Some("Type a command and press the tick"), &[&w(&ent)])); pg.upcast()
}

// ---------- Shortcuts ----------
/// Opens a small window that waits for a key combination and hands it to `done` in niri's spelling ("Super+Shift+T").
/// While it is open the compositor's own shortcuts are suspended, so combos that are already bound can be recorded.
fn capture_key(parent: &impl IsA<gtk::Widget>, title: &str, done: impl Fn(String) + 'static) {
    let d = adw::Dialog::builder().title(title).content_width(380).build();
    let l = gtk::Label::builder().label("Press the keys you want to use\n\nEsc cancels").justify(gtk::Justification::Center).margin_top(36).margin_bottom(36).margin_start(24).margin_end(24).build(); l.add_css_class("title-3");
    d.set_child(Some(&l));
    let kc = gtk::EventControllerKey::new(); kc.set_propagation_phase(gtk::PropagationPhase::Capture);
    let d2 = d.clone();
    kc.connect_key_pressed(move |_, key, code, st| {
        let n = key.name().map(|n| n.to_string()).unwrap_or_default();
        if ["Shift_", "Control_", "Alt_", "Super_", "Meta_", "Hyper_", "ISO_Level", "Caps_Lock", "Num_Lock"].iter().any(|p| n.starts_with(p)) { return gtk::glib::Propagation::Stop; } // wait for the real key
        let mut mods = vec![]; for (m, name) in [(gtk::gdk::ModifierType::SUPER_MASK, "Super"), (gtk::gdk::ModifierType::CONTROL_MASK, "Ctrl"), (gtk::gdk::ModifierType::ALT_MASK, "Alt"), (gtk::gdk::ModifierType::SHIFT_MASK, "Shift")] { if st.contains(m) { mods.push(name); } }
        if key == gtk::gdk::Key::Escape && mods.is_empty() { d2.close(); return gtk::glib::Propagation::Stop; }
        // the key without Shift, so Shift+1 is recorded as Shift+1 and not as "exclam"
        let base = gtk::gdk::Display::default().and_then(|dp| dp.map_keycode(code)).and_then(|v| v.into_iter().find(|(k, _)| k.group() == 0 && k.level() == 0).map(|(_, v)| v)).unwrap_or(key);
        let name = base.name().map(|n| n.to_string()).unwrap_or(n); let name = if name.chars().count() == 1 { name.to_uppercase() } else { name };
        mods.push(&name); done(mods.join("+")); d2.close(); gtk::glib::Propagation::Stop });
    d.add_controller(kc); d.present(Some(parent));
    if let Some(t) = parent.root().and_then(|r| r.surface()).and_then(|s| s.downcast::<gtk::gdk::Toplevel>().ok()) { t.inhibit_system_shortcuts(None::<&gtk::gdk::Event>); d.connect_closed(move |_| t.restore_system_shortcuts()); }
}
fn keycap_text(k: &str) -> String { k.replace("Mod+", "Super+").replace('+', " + ") }
fn kdl_str(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn shortcuts_page() -> gtk::Widget {
    let t = read(); let (s, e) = block(&t, "binds").unwrap_or((0, 0));
    let search = gtk::SearchEntry::builder().placeholder_text("Search shortcuts").hexpand(true).build();
    let add = gtk::Button::with_label("Add shortcut"); add.add_css_class("suggested-action");
    let top = gtk::Box::builder().spacing(8).margin_top(12).margin_start(16).margin_end(16).build(); top.append(&search); top.append(&add);
    let hint = gtk::Label::builder().label("Click a key combination to change it").xalign(0.0).margin_start(18).margin_top(6).css_classes(["dim-label"]).build();
    let lst = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).margin_start(16).margin_end(16).margin_top(10).margin_bottom(16).build(); lst.add_css_class("boxed-list");
    let add_row = { let lst = lst.clone(); move |key: String, desc: String| {
        let cur = Rc::new(RefCell::new(key)); let r = ar(&desc, None);
        let cap = gtk::Button::builder().label(keycap_text(&cur.borrow())).valign(gtk::Align::Center).tooltip_text("Change the shortcut").build(); cap.add_css_class("keycap"); cap.add_css_class("flat"); r.add_suffix(&cap);
        r.set_widget_name(&format!("{} {desc}", keycap_text(&cur.borrow())).to_lowercase()); lst.append(&r);
        let (cap2, r2) = (cap.clone(), r.clone());
        cap.connect_clicked(move |b| { let (cur, cap, r, desc) = (cur.clone(), cap2.clone(), r2.clone(), desc.clone());
            capture_key(b, &format!("New shortcut for “{desc}”"), move |new| {
                let old = cur.borrow().clone(); if new == old.replace("Mod+", "Super+") { return; }
                let (o, n) = (old.clone(), new.clone());
                let ok = edit(move |t| { let Some((s, e)) = block(t, "binds") else { return t.to_string() }; let r = re(&format!(r"(?m)^([ \t]*){}([ \t]+[\w-]+=|[ \t]*\{{)", esc(&o)));
                    format!("{}{}{}", &t[..s], rep(&t[s..e], &r, |m| format!("{}{}{}", &m[1], n, &m[2])), &t[e..]) });
                if ok { *cur.borrow_mut() = new.clone(); cap.set_label(&keycap_text(&new)); r.set_widget_name(&format!("{} {desc}", keycap_text(&new)).to_lowercase()); } }); });
    } };
    for m in re(r#"(?m)^[ \t]*([\w+]+)((?:[ \t]+[\w-]+=(?:"[^"]*"|\w+))*)[ \t]*\{([^}]*)\}"#).captures_iter(&t[s + t[s..e].find('{').map(|i| i + 1).unwrap_or(0)..e]) {
        let act = m[3].trim().trim_end_matches(';').trim().to_string();
        let desc = if let Some(c) = re(r#"hotkey-overlay-title="([^"]*)""#).captures(&m[2]) { c[1].to_string() }
            else if act.starts_with("spawn") { format!("Run {}", re(r"^spawn(-sh)?\s+").replace(&act, "").replace("\" \"", " ").trim_matches('"')) }
            else { let a = act.replace('-', " "); let mut c = a.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() };
        add_row(m[1].to_string(), desc);
    }
    { let s2 = search.clone(); lst.set_filter_func(move |r| r.widget_name().contains(&s2.text().to_lowercase())); }
    { let l2 = lst.clone(); search.connect_search_changed(move |_| l2.invalidate_filter()); }
    { let add_row = add_row.clone(); add.connect_clicked(move |b| {
        let name = adw::EntryRow::builder().title("Name").build(); let cmd = adw::EntryRow::builder().title("Command to run").build(); let keyrow = ar("Keys", Some("Not set")); let pick = gtk::Button::builder().label("Set…").valign(gtk::Align::Center).build(); keyrow.add_suffix(&pick);
        let chosen: Rc<RefCell<String>> = Default::default();
        { let (chosen, keyrow) = (chosen.clone(), keyrow.clone()); pick.connect_clicked(move |b| { let (chosen, keyrow) = (chosen.clone(), keyrow.clone()); capture_key(b, "New shortcut", move |k| { keyrow.set_subtitle(&keycap_text(&k)); *chosen.borrow_mut() = k; }); }); }
        let lb = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).build(); lb.add_css_class("boxed-list"); lb.append(&name); lb.append(&cmd); lb.append(&keyrow);
        let d = adw::AlertDialog::new(Some("Add a shortcut"), Some("Runs a command when you press the keys")); d.set_extra_child(Some(&lb)); d.add_responses(&[("cancel", "Cancel"), ("add", "Add")]); d.set_response_appearance("add", adw::ResponseAppearance::Suggested);
        let add_row = add_row.clone(); d.connect_response(None, move |_, r| { if r != "add" { return; }
            let (key, title, command) = (chosen.borrow().clone(), name.text().to_string(), cmd.text().to_string()); if key.is_empty() || command.trim().is_empty() { toast("Needs a command and keys"); return; }
            let title = if title.trim().is_empty() { format!("Run {command}") } else { title };
            let line = format!("    {key} hotkey-overlay-title=\"{}\" {{ spawn-sh \"{}\"; }}\n", kdl_str(&title), kdl_str(&command));
            if edit(move |t| { let Some((_, e)) = block(t, "binds") else { return t.to_string() }; format!("{}{}{}", &t[..e - 1], line, &t[e - 1..]) }) { add_row(key, title); } });
        d.present(Some(b)); }); }
    let sw = gtk::ScrolledWindow::builder().vexpand(true).child(&lst).build(); let b = gtk::Box::new(gtk::Orientation::Vertical, 0); b.append(&top); b.append(&hint); b.append(&sw); b.upcast()
}

// ---------- System ----------
pub fn system_page() -> gtk::Widget {
    let c = cfg();
    page(&[group("Configuration", Some("Everything here is stored in ~/.config/niri/config.kdl"), &[
        &w(&action_row("Check config", Some("Make sure there are no mistakes"), "Check", { let c = c.clone(); move || toast(if run_ok(&["niri", "validate", "-c", &c]) { "Config is valid" } else { "Config has errors" }) })),
        &w(&action_row("Undo last change", Some("Go back to the version before your last edit"), "Restore", { let c = c.clone(); move || { if std::fs::copy(format!("{c}.prev"), &c).is_ok() { toast("Previous version restored") } else { toast("No previous version") } } })),
        &w(&action_row("Edit config by hand", Some("For advanced users"), "Open", { let c = c.clone(); move || spawn(&["kitty", "micro", &c]) })),
        &w(&action_row("Open config folder", None, "Open", || spawn(&["xdg-open", &format!("{}/.config/niri", home())])))]),
        group("Session", None, &[&w(&action_row("Reload startup apps", Some("Restart bar, notifications and wallpaper"), "Restart", || { spawn(&["bar-run"]); toast("Done") }))])])
}

// ---------- About ----------
/// logo of the running distribution: the os-release LOGO icon name, then common file locations, then a generic icon
fn distro_logo(osr: &str, size: i32) -> Option<gtk::Image> {
    let get = |k: &str| re(&format!(r#"(?m)^{k}="?([^"\n]*)"?"#)).captures(osr).map(|m| m[1].to_string()).unwrap_or_default();
    let (logo, id) = (get("LOGO"), get("ID")); let theme = gtk::IconTheme::for_display(&gtk::gdk::Display::default()?);
    for n in [logo.clone(), format!("distributor-logo-{id}"), format!("{id}-logo"), id.clone(), "distributor-logo".into()] { if !n.is_empty() && theme.has_icon(&n) { let i = gtk::Image::from_icon_name(&n); i.set_pixel_size(size); return Some(i); } }
    for f in [format!("/usr/share/icons/{logo}.svg"), format!("/usr/share/pixmaps/{logo}.svg"), format!("/usr/share/pixmaps/{logo}.png"), format!("/usr/share/pixmaps/{id}-logo.svg"), format!("/usr/share/pixmaps/{id}.svg")] {
        if !logo.is_empty() && std::path::Path::new(&f).exists() { let i = gtk::Image::from_file(&f); i.set_pixel_size(size); return Some(i); } }
    None
}
pub fn about_page() -> gtk::Widget {
    let osr = rd("/etc/os-release"); let pretty = re(r#"(?m)^PRETTY_NAME="?([^"\n]*)"?"#).captures(&osr).map(|m| m[1].to_string()).unwrap_or("?".into());
    let hero = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).halign(gtk::Align::Center).margin_top(24).margin_bottom(8).build();
    // Niriel's logo next to the logo of the distribution it runs on
    let logos = gtk::Box::builder().spacing(18).halign(gtk::Align::Center).valign(gtk::Align::Center).build();
    let mine = gtk::Image::from_icon_name("niriel"); mine.set_pixel_size(88); logos.append(&mine);
    if let Some(d) = distro_logo(&osr, 88) { logos.append(&gtk::Label::builder().label("+").css_classes(["title-1", "dim-label"]).build()); logos.append(&d); }
    hero.append(&logos);
    let t = gtk::Label::new(Some("Niriel")); t.add_css_class("hero"); hero.append(&t); let v = gtk::Label::new(Some("Version 2.0 · native Rust")); v.add_css_class("dim-label"); hero.append(&v);
    let hb = adw::PreferencesGroup::new(); hb.add(&hero);
    let ab = group("", None, &[&w(&ar("Created by", Some("Rafael Nuansa Ramadhon"))), &w(&ar("From", Some("Indonesia 🇮🇩"))), &w(&ar("What it is", Some("A friendly control panel for the niri compositor, the top bar and the desktop around it. Everything you change is saved in plain config files, so nothing is locked in.")))]);
    let sy = group("This system", None, &[&w(&ar("Distribution", Some(&pretty))), &w(&ar("niri", Some(&run(&["niri", "--version"])))), &w(&ar("Kernel", Some(&run(&["uname", "-r"])))),
        &w(&ar("GTK / libadwaita", Some(&format!("{}.{} / {}.{}", gtk::major_version(), gtk::minor_version(), adw::major_version(), adw::minor_version()))))]);
    let cpu = rd("/proc/cpuinfo"); let model = re(r"(?m)^model name\s*:\s*(.*)$").captures(&cpu).map(|m| m[1].trim().to_string()).unwrap_or("?".into()); let threads = cpu.matches("processor\t").count();
    let mem_gb = re(r"MemTotal:\s+(\d+)").captures(&rd("/proc/meminfo")).and_then(|m| m[1].parse::<f64>().ok()).unwrap_or(0.0) / 1048576.0;
    let gpu = run(&["sh", "-c", "lspci 2>/dev/null | grep -iE 'vga|3d|display' | sed -E 's/^[0-9a-f:.]+ [^:]*: //; s/ [(]rev.*//' | head -2"]).replace('\n', " · ");
    let dmi = |f: &str| rd(&format!("/sys/devices/virtual/dmi/id/{f}")).trim().to_string(); let host = format!("{} {}", dmi("sys_vendor"), dmi("product_name"));
    let disk = run(&["sh", "-c", "df -h --output=used,size,pcent / | tail -1"]); let d: Vec<&str> = disk.split_whitespace().collect();
    let up = rd("/proc/uptime").split_whitespace().next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) as u64;
    let scr = niri_json(&["outputs"]).as_object().map(|o| o.iter().filter_map(|(n, v)| v["logical"].as_object().map(|l| format!("{n} {}×{} @{}", l["width"], l["height"], l["scale"]))).collect::<Vec<_>>().join(" · ")).unwrap_or_default();
    let hw = group("Device", None, &[&w(&ar("Model", Some(host.trim()))), &w(&ar("Processor", Some(&format!("{model} · {threads} threads")))), &w(&ar("Memory", Some(&format!("{mem_gb:.1} GiB")))),
        &w(&ar("Graphics", Some(if gpu.is_empty() { "?" } else { &gpu }))), &w(&ar("Storage", Some(&if d.len() == 3 { format!("{} used of {} ({})", d[0], d[1], d[2]) } else { "?".into() }))),
        &w(&ar("Screens", Some(&scr))), &w(&ar("Uptime", Some(&format!("{}h {}m", up / 3600, up % 3600 / 60)))), &w(&ar("Host name", Some(&run(&["hostname"]))))]);
    page(&[hb, ab, hw, sy])
}

// ---------- Fonts ----------
const FALLBACK: &str = "JetBrainsMono Nerd Font";
/// Light / Dark cards with a drawn preview of each
pub fn scheme_picker() -> gtk::Widget {
    crate::previews::style_picker("Appearance", &["Light", "Dark"], is_light() as usize ^ 1, crate::previews::scheme, |i| { json_set(&app_file(), "scheme", serde_json::json!(if i == 1 { "dark" } else { "light" })); apply_theme(); })
}
pub fn fonts_page() -> gtk::Widget {
    let h = home(); let gtk3 = format!("{h}/.config/gtk-3.0/settings.ini"); let ala = format!("{h}/.config/kitty/kitty.conf");
    let ui = re(r"(?m)^gtk-font-name=(.+?) (\d+)$").captures(&rd(&gtk3)).map(|m| (m[1].to_string(), m[2].parse::<i64>().unwrap_or(11))).unwrap_or(("Maple Mono".into(), 11));
    let mono = re(r"(?m)^font_family\s+(.+)$").captures(&rd(&ala)).map(|m| m[1].trim().to_string()).unwrap_or("Maple Mono".into());
    let msz = re(r"(?m)^font_size\s+([\d.]+)").captures(&rd(&ala)).and_then(|m| m[1].parse::<f64>().ok()).unwrap_or(11.0) as i64;
    let st = Rc::new(RefCell::new((ui.0, ui.1, mono, msz)));
    let pv = gtk::Label::builder().xalign(0.0).wrap(true).margin_top(14).margin_bottom(14).margin_start(14).margin_end(14).build();
    let show = { let (st, pv) = (st.clone(), pv.clone()); move || { let s = st.borrow(); pv.set_markup(&format!("<span font_family='{}' size='{}'>The quick brown fox jumps over the lazy dog\n<b>Bold</b> and regular text, 0123456789</span>\n<span font_family='{}' size='{}'>fn main() {{ println!(\"hello\"); }}</span>", gtk::glib::markup_escape_text(&s.0), s.1 * 1024, gtk::glib::markup_escape_text(&s.2), s.3 * 1024)); } }; show();
    let apply = { let (st, show) = (st.clone(), show.clone()); move || { show(); let st = st.clone(); later("fonts", 800, move || { let s = st.borrow().clone(); apply_fonts(&s.0, s.1, &s.2, s.3) }); } };
    let fbtn = |is_ui: bool| { let b = gtk::FontDialogButton::new(Some(gtk::FontDialog::new())); b.set_valign(gtk::Align::Center); b.set_level(gtk::FontLevel::Family);
        b.set_font_desc(&gtk::pango::FontDescription::from_string(&(if is_ui { st.borrow().0.clone() } else { st.borrow().2.clone() })));
        let (st, apply) = (st.clone(), apply.clone()); b.connect_font_desc_notify(move |x| { if !ready() { return; } let fam = x.font_desc().and_then(|d| d.family().map(|f| f.to_string())).unwrap_or_default(); if fam.is_empty() { return; } { let mut s = st.borrow_mut(); if is_ui { s.0 = fam } else { s.2 = fam } } apply(); }); b };
    let frow = |title: &str, sub: &str, is_ui: bool| { let r = ar(title, Some(sub)); r.add_suffix(&fbtn(is_ui)); w(&r) };
    let srow = |title: &str, is_ui: bool, lo: f64, hi: f64| { let (st2, ap) = (st.clone(), apply.clone()); let v = if is_ui { st.borrow().1 } else { st.borrow().3 } as f64; let r = adw::SpinRow::with_range(lo, hi, 1.0); r.set_title(title); r.set_value(v);
        r.connect_value_notify(move |x| { if !ready() { return; } { let mut s = st2.borrow_mut(); if is_ui { s.1 = x.value() as i64 } else { s.3 = x.value() as i64 } } ap(); }); w(&r) };
    page(&[group("Preview", None, &[&w(&pv)]),
           group("Interface font", Some("Menus, bar, notifications and apps"), &[&frow("Font", "Used everywhere in the interface", true), &srow("Size", true, 8.0, 20.0)]),
           group("Monospace font", Some("Terminal and code"), &[&frow("Font", "Used by the terminal and fixed-width text", false), &srow("Size", false, 8.0, 24.0)]),
           group("", None, &[&w(&ar("Icons keep working", Some(&format!("{FALLBACK} stays as the fallback for bar and menu icons"))))])])
}
fn apply_fonts(ui: &str, ui_sz: i64, mono: &str, mono_sz: i64) {
    let h = home();
    for f in [format!("{h}/.config/gtk-3.0/settings.ini"), format!("{h}/.config/gtk-4.0/settings.ini")] { if std::path::Path::new(&f).exists() { write_file(&f, &rep(&rd(&f), &re(r"(?m)^gtk-font-name=.*$"), |_| format!("gtk-font-name={ui} {ui_sz}"))); } }
    for (k, fam, sz) in [("font-name", ui, ui_sz), ("document-font-name", ui, ui_sz), ("monospace-font-name", mono, mono_sz)] { run(&["gsettings", "set", "org.gnome.desktop.interface", k, &format!("{fam} {sz}")]); }
    let alias = |n: &str, fam: &str| format!("  <alias binding=\"same\"><family>{n}</family><prefer><family>{fam}</family><family>{FALLBACK}</family></prefer></alias>\n");
    let fcf = format!("{h}/.config/fontconfig/conf.d/60-maple-mono.conf"); let _ = std::fs::create_dir_all(format!("{h}/.config/fontconfig/conf.d"));
    let _ = std::fs::write(&fcf, format!("<?xml version=\"1.0\"?>\n<!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\">\n<fontconfig>\n{}{}</fontconfig>\n", alias("monospace", mono), ["sans-serif", "serif", "system-ui"].iter().map(|n| alias(n, ui)).collect::<String>()));
    run(&["fc-cache", "-f"]);
    let kc = format!("{h}/.config/kitty/kitty.conf");
    if std::path::Path::new(&kc).exists() { let t = rep(&rd(&kc), &re(r"(?m)^font_family .*$"), |_| format!("font_family      {mono}")); write_file(&kc, &rep(&t, &re(r"(?m)^font_size .*$"), |_| format!("font_size        {mono_sz}.0"))); run(&["pkill", "-USR1", "kitty"]); }
    let css = rd(&bar_css()); write_file(&bar_css(), &rep(&css, &re(&format!(r#"font-family: "[^"]*", "{}"; font-size: \d+px;"#, esc(FALLBACK))), |_| format!("font-family: \"{ui}\", \"{FALLBACK}\"; font-size: {}px;", (ui_sz + 1).max(9))));
    let mako = format!("{h}/.config/mako/config"); if std::path::Path::new(&mako).exists() { write_file(&mako, &rep(&rd(&mako), &re(r"(?m)^font=.*$"), |_| format!("font={ui} {}", (ui_sz - 1).max(8)))); run(&["makoctl", "reload"]); }
    let fz = format!("{h}/.config/fuzzel/fuzzel.ini"); let size = re(r"size=(\d+)").captures(&ini_get(&fz, "main", "font", "x:size=14")).map(|m| m[1].to_string()).unwrap_or("14".into());
    ini_set(&fz, "main", "font", &format!("{ui}:size={size}, {FALLBACK}:size={size}"));
    toast("Fonts applied. Reopen apps to see them");
}

// ---------- App launcher (built-in Rust launcher) ----------
pub fn launcher_page() -> gtk::Widget {
    let h = home(); let fz = format!("{h}/.config/fuzzel/fuzzel.ini"); // settings file shared with the launcher
    let (list_g, grid_g) = launcher_extra_groups(); let (lg2, gg2) = (list_g.clone(), grid_g.clone());
    let lay = { let cur = json_file(&app_file())["launcher_layout"].as_str() == Some("grid"); let _ = cur;
        let c0 = cur as usize; crate::previews::style_picker("Layout", &["List", "Grid"], c0, crate::previews::launcher, move |i| { json_set(&app_file(), "launcher_layout", serde_json::json!(if i == 1 { "grid" } else { "list" })); lg2.set_visible(i == 0); gg2.set_visible(i == 1); toast("Saved"); }) };
    list_g.set_visible(!(json_file(&app_file())["launcher_layout"].as_str() == Some("grid"))); grid_g.set_visible(json_file(&app_file())["launcher_layout"].as_str() == Some("grid"));
    let g1 = group("App launcher", Some("Opens with Super+Space or Super+D"), &[&w(&action_row("Try it", Some("Open the launcher now"), "Open", || spawn(&["rslauncher"]))), &lay]);
    let fzg = { let fz = fz.clone(); move |k: &str, d: &str| ini_get(&fz, "main", k, d) };
    // (key, title, sub, lo, hi, default, section)
    let spec: [(&str, &str, Option<&str>, f64, f64, &str, &str); 8] = [("width", "Width", Some("In characters"), 20.0, 90.0, "46", "main"), ("lines", "Visible results", Some("How many rows are shown"), 3.0, 15.0, "7", "main"), ("line-height", "Row height", Some("In pixels"), 16.0, 60.0, "34", "main"),
        ("size", "Text size", None, 8.0, 28.0, "14", "main"), ("radius", "Corner roundness", Some("In pixels"), 0.0, 40.0, "18", "border"), ("inner-pad", "Row padding", None, 0.0, 30.0, "10", "main"), ("horizontal-pad", "Side padding", None, 0.0, 60.0, "20", "main"), ("vertical-pad", "Top and bottom padding", None, 0.0, 60.0, "16", "main")];
    let spins: Rc<RefCell<Vec<(String, adw::SpinRow)>>> = Rc::new(RefCell::new(vec![])); let mut ctrl: Vec<gtk::Widget> = vec![];
    for (key, title, sub, lo, hi, d, sec) in spec {
        let v = if key == "size" { re(r"size=(\d+)").captures(&fzg("font", "x:size=14")).and_then(|m| m[1].parse().ok()).unwrap_or(14.0) } else { ini_get(&fz, sec, key, d).parse::<f64>().unwrap_or(d.parse().unwrap()) };
        let fz2 = fz.clone(); let r = spin_row(title, sub, lo, hi, 1.0, 0, v, move |v| { let v = v as i64;
            if key == "size" { let f = ini_get(&fz2, "main", "font", "Maple Mono:size=14"); ini_set(&fz2, "main", "font", &rep(&f, &re(r"size=\d+"), |_| format!("size={v}"))); } else { ini_set(&fz2, sec, key, &v.to_string()); if key == "radius" { glass_write(&glass_read()); } } toast("Saved"); });
        spins.borrow_mut().push((key.to_string(), r.clone())); ctrl.push(w(&r));
    }
    let icons = { let fz2 = fz.clone(); switch_row("App icons", Some("Hide them for a denser list"), fzg("icons-enabled", "yes") != "no", move |on| { ini_set(&fz2, "main", "icons-enabled", if on { "yes" } else { "no" }); toast("Saved"); }) };
    let anchor = fzg("anchor", "top"); let pos = { let fz2 = fz.clone(); combo_row("Position", Some("Where the launcher appears"), &["Top", "Center", "Bottom"], match anchor.as_str() { "center" => 1, "bottom" => 2, _ => 0 }, move |i| { ini_set(&fz2, "main", "anchor", ["top", "center", "bottom"][i as usize]); toast("Saved"); }) };
    let presets: [(&str, [i64; 8], bool); 3] = [("Compact", [30, 6, 24, 12, 12, 4, 14, 10], false), ("Comfortable", [46, 7, 34, 14, 18, 10, 20, 16], true), ("Large", [56, 9, 40, 16, 22, 12, 26, 20], true)];
    let pre = { let (spins, icons) = (spins.clone(), icons.clone()); combo_row("Size preset", Some("Pick a starting point, then fine-tune below"), &["Custom", "Compact", "Comfortable", "Large"], 0, move |i| { if i == 0 { return; } let (_, vals, ic) = &presets[i as usize - 1]; icons.set_active(*ic); for (n, (_, sp)) in spins.borrow().iter().enumerate() { sp.set_value(vals[n] as f64); } }) };
    let g2 = group("Look", Some("Transparency is under Glass."), &[&w(&pre), &w(&pos), &w(&icons)]);
    let g3 = group("Fine-tune", None, &ctrl.iter().collect::<Vec<_>>());
    page(&[g1, list_g, grid_g, g2, g3])
}
fn launcher_extra_groups() -> (adw::PreferencesGroup, adw::PreferencesGroup) {
    let st = json_file(&app_file()); let n = |k: &str, d: f64| st[k].as_f64().unwrap_or(d); let b = |k: &str| st[k].as_bool().unwrap_or(true);
    let save = |k: &'static str, v: serde_json::Value| { json_set(&app_file(), k, v); toast("Saved"); };
    let list = group("List options", Some("Used when the layout is List"), &[
        &w(&switch_row("Show descriptions", Some("The grey text after each app name"), b("launcher_desc"), move |on| save("launcher_desc", serde_json::json!(on)))),
        &w(&spin_row("Icon size", Some("0 = follows the row height"), 0.0, 64.0, 2.0, 0, n("launcher_list_icon", 0.0), move |v| save("launcher_list_icon", serde_json::json!(v as i64)))),
        &w(&switch_row("Show key hints", Some("The Enter, arrows and Esc bar at the bottom"), b("launcher_hints"), move |on| save("launcher_hints", serde_json::json!(on))))]);
    let grid = group("Grid options", Some("Used when the layout is Grid"), &[
        &w(&spin_row("Columns", None, 3.0, 10.0, 1.0, 0, n("launcher_cols", 6.0), move |v| save("launcher_cols", serde_json::json!(v as i64)))),
        &w(&spin_row("Visible rows", None, 2.0, 8.0, 1.0, 0, n("launcher_rows", 4.0), move |v| save("launcher_rows", serde_json::json!(v as i64)))),
        &w(&spin_row("Icon size", Some("In pixels"), 24.0, 96.0, 4.0, 0, n("launcher_icon", 48.0), move |v| save("launcher_icon", serde_json::json!(v as i64)))),
        &w(&switch_row("Show app names", Some("Off = icons only, names stay in the tooltip"), b("launcher_names"), move |on| save("launcher_names", serde_json::json!(on)))),
        &w(&switch_row("Show key hints", None, b("launcher_hints"), move |on| save("launcher_hints", serde_json::json!(on))))]);
    (list, grid)
}
