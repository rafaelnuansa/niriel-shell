//! Date & time + language, icons & cursor, lock screen & idle.
use crate::util::*;
use adw::prelude::*;
use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;

fn gset(schema: &str, key: &str, v: &str) { run(&["gsettings", "set", schema, key, v]); }
fn gget(key: &str) -> String { run(&["gsettings", "get", "org.gnome.desktop.interface", key]).trim_matches('\'').to_string() }
fn changed() { toast("Saved"); }

// ---------- Date, time & language ----------
pub fn datetime_page() -> gtk::Widget {
    let cur_tz = run(&["timedatectl", "show", "-p", "Timezone", "--value"]);
    let tz = adw::EntryRow::builder().title("Time zone, e.g. Asia/Jakarta").text(&cur_tz).show_apply_button(true).build();
    tz.connect_apply(|e| { let v = e.text().to_string(); let ok = run(&["timedatectl", "list-timezones"]).lines().any(|l| l == v);
        if !ok { toast("Unknown time zone. Format: Region/City"); return; } toast(if run_ok(&["timedatectl", "set-timezone", &v]) { "Time zone changed" } else { "Not allowed: authentication was cancelled" }); });
    let ntp = switch_row("Set the time automatically", Some("Keep the clock in sync over the internet"), run(&["timedatectl", "show", "-p", "NTP", "--value"]) == "yes", |on| { if !run_ok(&["timedatectl", "set-ntp", if on { "true" } else { "false" }]) { toast("Not allowed: authentication was cancelled"); } });
    let now = run(&["date", "+%A, %d %B %Y · %H:%M"]);
    let clock_note = ar("Bar clock format", Some("Dates and 24-hour time are in Top bar → Widget options")); 
    // language: generated locales; a few common ones can be generated on demand
    let cur = run(&["sh", "-c", "localectl status | sed -n 's/.*LANG=\\([^ ]*\\).*/\\1/p' | head -1"]);
    let have: Vec<String> = run(&["locale", "-a"]).lines().filter(|l| l.contains("utf8") && !l.starts_with("C")).map(String::from).collect();
    let labels: Vec<&str> = have.iter().map(|s| s.as_str()).collect();
    let lang = combo_row("Language", Some("Applies after you log in again"), &labels, have.iter().position(|l| *l == cur.replace("UTF-8", "utf8")).unwrap_or(0) as u32, {
        let have = have.clone(); move |i| { let l = have[i as usize].replace("utf8", "UTF-8"); toast(if run_ok(&["localectl", "set-locale", &format!("LANG={l}")]) { "Language set · log in again to use it" } else { "Not allowed: authentication was cancelled" }); } });
    let add = |title: &'static str, loc: &'static str| w(&action_row(title, Some(&format!("{loc} UTF-8 · needs administrator rights")), "Add", move || {
        let cmd = format!("grep -q '^{loc}.UTF-8' /etc/locale.gen || sed -i 's/^#\\s*{loc}.UTF-8/{loc}.UTF-8/' /etc/locale.gen; locale-gen");
        toast("Generating, please wait…"); spawn(&["pkexec", "sh", "-c", &cmd]); }));
    let cal_get = |k: &str| json_file(&app_file())["calendar"][k].clone();
    let cal_set = |k: &'static str, v: serde_json::Value| { let mut o = json_file(&app_file()); if !o["calendar"].is_object() { o["calendar"] = serde_json::json!({}); } o["calendar"][k] = v; let _ = std::fs::write(app_file(), serde_json::to_string_pretty(&o).unwrap_or_default()); changed(); };
    let sizes = ["small", "medium", "large"]; let csz = cal_get("size"); let csz = csz.as_str().unwrap_or("large").to_string();
    let c1 = combo_row("Calendar size", Some("The calendar that opens from the clock"), &["Small", "Medium", "Large"], sizes.iter().position(|x| *x == csz).unwrap_or(2) as u32, move |i| cal_set("size", serde_json::json!(sizes[i as usize])));
    let ws0 = cal_get("week_start"); let c2 = combo_row("Week starts on", None, &["Monday", "Sunday"], if ws0.as_str() == Some("sun") { 1 } else { 0 }, move |i| cal_set("week_start", serde_json::json!(if i == 1 { "sun" } else { "mon" })));
    let c3 = switch_row("Show week numbers", None, cal_get("week_numbers").as_bool().unwrap_or(false), move |on| cal_set("week_numbers", serde_json::json!(on)));
    page(&[group("Date and time", Some(&now), &[&w(&tz), &w(&ntp), &w(&clock_note)]), group("Calendar", Some("Opens when you click the clock"), &[&w(&c1), &w(&c2), &w(&c3)]), group("Language and region", None, &[&w(&lang)]),
        group("Add a language", Some("Generates the locale, then pick it above (reopen this page)"), &[&add("Indonesian", "id_ID"), &add("English (UK)", "en_GB"), &add("Japanese", "ja_JP"), &add("German", "de_DE"), &add("Arabic", "ar_SA")])])
}

// ---------- Icons & cursor ----------
fn themes(cursor: bool) -> Vec<String> {
    let h = home(); let mut v: Vec<String> = vec![];
    for d in ["/usr/share/icons".to_string(), format!("{h}/.local/share/icons"), format!("{h}/.icons")] { if let Ok(rd) = std::fs::read_dir(d) { for e in rd.flatten() { let p = e.path();
        let ok = if cursor { p.join("cursors").is_dir() } else { p.join("index.theme").exists() && !p.join("cursors").is_dir() || p.join("index.theme").exists() && p.join("16x16").exists() || p.join("scalable").exists() || p.join("symbolic").exists() };
        if ok { if let Some(n) = p.file_name().and_then(|n| n.to_str()) { if !["hicolor", "locolor", "default"].contains(&n) && !v.contains(&n.to_string()) { v.push(n.to_string()); } } } } } }
    v.sort_by_key(|s| s.to_lowercase()); v
}
pub fn icons_page() -> gtk::Widget {
    let (icons, curs) = (themes(false), themes(true));
    let (ci, cc) = (gget("icon-theme"), gget("cursor-theme"));
    let ic = { let l: Vec<&str> = icons.iter().map(|s| s.as_str()).collect(); let ic2 = icons.clone();
        combo_row("Icon theme", Some("Icons in apps, the launcher and file manager"), &l, icons.iter().position(|x| *x == ci).unwrap_or(0) as u32, move |i| { gset("org.gnome.desktop.interface", "icon-theme", &format!("'{}'", ic2[i as usize])); changed(); }) };
    let cu = { let l: Vec<&str> = curs.iter().map(|s| s.as_str()).collect(); let c2 = curs.clone();
        combo_row("Cursor theme", Some("Takes effect in apps you open afterwards"), &l, curs.iter().position(|x| *x == cc).unwrap_or(0) as u32, move |i| { let n = &c2[i as usize]; gset("org.gnome.desktop.interface", "cursor-theme", &format!("'{n}'")); line_set(&["cursor"], "xcursor-theme", Some(&format!("\"{n}\"")), true); changed(); }) };
    let sz = spin_row("Cursor size", None, 16.0, 64.0, 2.0, 0, gget("cursor-size").parse().unwrap_or(24.0), |v| { gset("org.gnome.desktop.interface", "cursor-size", &(v as i64).to_string()); line_set(&["cursor"], "xcursor-size", Some(&(v as i64).to_string()), true); changed(); });
    let tip = ar("More icons", Some("Install a theme (for example papirus-icon-theme or a Material 3 pack) and it shows up here"));
    let styles = ["nerd", "material", "theme"]; let cur_style = json_file(&app_file())["bar_icons"].as_str().unwrap_or("nerd").to_string();
    let style = {
        let glyph = |i: usize| -> gtk::Widget { let b = gtk::Box::builder().spacing(14).halign(gtk::Align::Center).valign(gtk::Align::Center).height_request(76).build();
            for k in 0..3 { match i {
                0 => { let l = gtk::Label::new(Some(["\u{F05A9}", "\u{F057E}", "\u{F0079}"][k])); l.set_markup(&format!("<span font_family='Symbols Nerd Font, JetBrainsMono Nerd Font' size='20000'>{}</span>", ["\u{F05A9}", "\u{F057E}", "\u{F0079}"][k])); b.append(&l); }
                1 => { let l = gtk::Label::new(Some(["wifi", "volume_up", "battery_full"][k])); l.set_markup(&format!("<span font_family='Material Symbols Rounded' size='20000'>{}</span>", ["wifi", "volume_up", "battery_full"][k])); b.append(&l); }
                _ => { let im = gtk::Image::from_icon_name(["network-wireless-symbolic", "audio-volume-high-symbolic", "battery-symbolic"][k]); im.set_pixel_size(20); b.append(&im); } } }
            b.upcast() };
        crate::previews::style_picker_with("Bar and control center icons", &["Nerd Font glyphs", "Material Symbols", "Current icon theme"], styles.iter().position(|x| *x == cur_style).unwrap_or(0), glyph, move |i| {
            json_set(&app_file(), "bar_icons", serde_json::json!(styles[i])); crate::pages3::restart_bar(); run(&["pkill", "-x", "rsnotify"]); spawn(&["rsnotify"]); changed(); }) };
    page(&[group("Style", Some("Material Symbols = Material 3 font. Current icon theme = the symbolic icons of the theme chosen below"), &[&style]), group("Icons", None, &[&w(&ic), &w(&tip)]), group("Cursor", None, &[&w(&cu), &w(&sz)])])
}

// ---------- Lock screen & idle ----------
pub fn wallpaper() -> String { re(r#"spawn-at-startup "swaybg" "-i" "([^"]+)""#).captures(&read()).map(|m| m[1].to_string()).unwrap_or_default() }
/// hyprlock follows the theme and mirrors the SDDM login: blurred wallpaper, date + big clock, avatar, name, pill password field.
pub fn lock_write() {
    let st = json_file(&app_file()); let light = st["scheme"].as_str() == Some("light");
    let (bg, fg) = if light { ("fef7ff", "1d1b20") } else { ("141218", "e6e0e9") };
    let img = if st["lock_wallpaper"].as_bool().unwrap_or(true) && !wallpaper().is_empty() { format!("path = {}\n    ", wallpaper()) } else { String::new() };
    let t = format!(r#"general {{ hide_cursor = true }}
background {{
    {img}color = rgba({bg}ff)
    blur_passes = 3
    blur_size = 8
    brightness = {}
}}
label {{
    text = cmd[update:60000] date +"%A, %-d %B"
    color = rgba({fg}d9)
    font_size = 24
    font_family = SF Pro Display
    position = 0, -90
    halign = center
    valign = top
}}
label {{
    text = cmd[update:1000] date +"%H:%M"
    color = rgba({fg}ff)
    font_size = 120
    font_family = SF Pro Display Semibold
    position = 0, -110
    halign = center
    valign = top
}}
image {{
    path = {}/.face
    size = 88
    rounding = 44
    border_size = 0
    position = 0, -20
    halign = center
    valign = center
}}
label {{
    text = $USER
    color = rgba({fg}ff)
    font_size = 20
    font_family = SF Pro Display Semibold
    position = 0, -90
    halign = center
    valign = center
}}
input-field {{
    size = 240, 36
    rounding = -1
    outline_thickness = 1
    outer_color = rgba({fg}24)
    inner_color = rgba({fg}29)
    font_color = rgba({fg}ff)
    font_family = SF Pro Display
    check_color = rgba({fg}4d)
    fail_color = rgba(ff8a80ff)
    placeholder_text = Enter Password
    fail_text = Incorrect password
    dots_size = 0.25
    dots_spacing = 0.3
    fade_on_empty = false
    position = 0, -140
    halign = center
    valign = center
}}
"#, if light { "0.9" } else { "0.65" }, home());
    let dir = format!("{}/.config/hypr", home()); let _ = std::fs::create_dir_all(&dir); write_file(&format!("{dir}/hyprlock.conf"), &t);
}
fn idle_get(k: &str, d: f64) -> f64 { json_file(&app_file())["idle"][k].as_f64().unwrap_or(d) }
fn idle_set(k: &'static str, v: f64) { let mut j = json_file(&app_file()); j["idle"][k] = serde_json::json!(v as i64); json_set(&app_file(), "idle", j["idle"].clone()); }
fn restart_idle() { run(&["pkill", "-x", "swayidle"]); spawn(&["niri-idle"]); }
// ---------- Login screen (SDDM) ----------
/// writes the login theme (QML + colours + wallpaper copy) into the cache and returns that folder
fn sddm_prepare() -> String {
    let (st, dir) = (json_file(&app_file()), format!("{}/.cache/niri-rust/sddm/niri-rust", home())); let _ = std::fs::create_dir_all(&dir);
    let light = st["scheme"].as_str() == Some("light"); let acc = st["accent"].as_str().unwrap_or("#6750a4").to_string(); let wp = wallpaper(); let has_bg = !wp.is_empty() && std::fs::copy(&wp, format!("{dir}/bg.jpg")).is_ok();
    let radius = ini_get(&format!("{}/.config/fuzzel/fuzzel.ini", home()), "border", "radius", "18");
    let (bg, fg) = if light { ("#fef7ff", "#1d1b20") } else { ("#141218", "#e6e0e9") };
    let _ = std::fs::write(format!("{dir}/Main.qml"), include_str!("../../../sddm/niri-rust/Main.qml")); let _ = std::fs::write(format!("{dir}/metadata.desktop"), include_str!("../../../sddm/niri-rust/metadata.desktop"));
    let _ = std::fs::write(format!("{dir}/theme.conf"), format!("[General]\nbg={bg}\nfg={fg}\naccent={acc}\nradius={radius}\nscrim={}\ncardAlpha=0.78\nbackground={}\n", if light { "0.25" } else { "0.35" }, if has_bg { "bg.jpg" } else { "" }));
    dir
}
fn sddm_install() {
    let dir = sddm_prepare();
    // runs as root through polkit: asks for the administrator password in the system dialog
    let cmd = format!("rm -rf /usr/share/sddm/themes/niri-rust && mkdir -p /usr/share/sddm/themes /etc/sddm.conf.d && cp -r '{dir}' /usr/share/sddm/themes/niri-rust && printf '[Theme]\\nCurrent=niri-rust\\n' > /etc/sddm.conf.d/zz-niri-rust.conf");
    spawn(&["pkexec", "sh", "-c", &cmd]); toast("Waiting for administrator approval…");
}
fn rgba(h: &str) -> (f64, f64, f64) { let c = gtk::gdk::RGBA::parse(h).unwrap_or(gtk::gdk::RGBA::BLACK); (c.red() as f64, c.green() as f64, c.blue() as f64) }
/// 16:9 rounded frame around a preview
fn row_of(c: &impl IsA<gtk::Widget>) -> gtk::Widget { adw::PreferencesRow::builder().child(c).activatable(false).selectable(false).build().upcast() }
fn frame(child: &impl IsA<gtk::Widget>) -> gtk::Widget {
    let f = gtk::Box::builder().halign(gtk::Align::Start).width_request(480).height_request(270).margin_top(10).margin_bottom(10).margin_start(12).overflow(gtk::Overflow::Hidden).css_classes(["card"]).build();
    child.set_hexpand(true); child.set_vexpand(true); f.append(child); row_of(&f)
}
/// mock of the lock screen, drawn from the same colours lock_write() hands to hyprlock
fn lock_preview() -> (gtk::Widget, gtk::Picture) {
    let st = json_file(&app_file()); let light = st["scheme"].as_str() == Some("light"); let acc = st["accent"].as_str().unwrap_or("#6750a4").to_string(); let accl = if light { acc.clone() } else { mix(&acc, "#ffffff", 0.6) };
    let bgc = if light { "#fef7ff" } else { "#141218" }; let wp = wallpaper();
    let pic = gtk::Picture::new(); pic.set_content_fit(gtk::ContentFit::Cover); if !wp.is_empty() { pic.set_paintable(thumb(&wp, 960).as_ref()); } pic.set_visible(st["lock_wallpaper"].as_bool().unwrap_or(true) && !wp.is_empty());
    let area = gtk::DrawingArea::new(); area.set_content_width(10); area.set_content_height(10);
    let fgc = if light { "#1d1b20" } else { "#e6e0e9" }; let _ = accl;
    area.set_draw_func(move |_, cr, w, h| {
        // a sketch of the lock screen: date, big clock, avatar and a pill password field (the same layout hyprlock draws)
        let (w, h) = (w as f64, h as f64); let (r, g, b) = rgba(bgc); let (fr, fg, fb) = rgba(fgc); let cx = w / 2.0;
        cr.set_source_rgba(r, g, b, 0.45); let _ = cr.paint();
        cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Bold);
        let text = |t: &str, size: f64, y: f64, a: f64| { cr.set_font_size(size); let e = cr.text_extents(t).unwrap(); cr.set_source_rgba(fr, fg, fb, a); cr.move_to(cx - e.width() / 2.0 - e.x_bearing(), y); let _ = cr.show_text(t); };
        text("Tuesday, 15 December", h * 0.055, h * 0.16, 0.85); text("16:00", h * 0.22, h * 0.36, 1.0);
        cr.set_source_rgba(fr, fg, fb, 0.16); cr.arc(cx, h * 0.55, h * 0.07, 0.0, std::f64::consts::TAU); let _ = cr.fill();
        text("rafael", h * 0.05, h * 0.71, 1.0);
        let (pw, ph) = (w * 0.34, h * 0.075); cr.new_sub_path(); cr.arc(cx - pw / 2.0 + ph / 2.0, h * 0.8 + ph / 2.0, ph / 2.0, std::f64::consts::FRAC_PI_2, 3.0 * std::f64::consts::FRAC_PI_2); cr.arc(cx + pw / 2.0 - ph / 2.0, h * 0.8 + ph / 2.0, ph / 2.0, -std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2); cr.close_path();
        cr.set_source_rgba(fr, fg, fb, 0.18); let _ = cr.fill();
    });
    let ov = gtk::Overlay::new(); let base = gtk::Box::new(gtk::Orientation::Vertical, 0); base.set_hexpand(true); base.set_vexpand(true);
    let (r, g, b) = rgba(bgc); let css = gtk::CssProvider::new(); css.load_from_data(&format!(".lockbase {{ background: rgb({},{},{}); }}", (r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)); base.add_css_class("lockbase");
    gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(), &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    ov.set_child(Some(&base)); ov.add_overlay(&pic); ov.add_overlay(&area); (frame(&ov), pic)
}
/// the real login greeter, run in SDDM's test mode and grabbed with grim (the screen is covered for a few seconds)
fn login_capture(pic: gtk::Picture, status: gtk::Label) {
    let dir = sddm_prepare(); let out = format!("{}/.cache/niri-rust/sddm-preview.png", home()); status.set_text("Capturing… the screen shows the login for a few seconds");
    let out2 = out.clone();
    crate::pages4::bg(move || {
        let name = serde_json::from_str::<serde_json::Value>(&run(&["niri", "msg", "--json", "focused-output"])).ok().and_then(|v| v["name"].as_str().map(String::from)).unwrap_or_default();
        let Ok(mut c) = std::process::Command::new("sddm-greeter-qt6").args(["--test-mode", "--theme", &dir]).env("QT_QPA_PLATFORM", "wayland").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() else { return false };
        std::thread::sleep(std::time::Duration::from_secs(4));
        let ok = std::process::Command::new("grim").args(if name.is_empty() { vec!["-t", "png", &out] } else { vec!["-o", &name, "-t", "png", &out] }).status().map(|s| s.success()).unwrap_or(false);
        let _ = c.kill(); let _ = c.wait(); ok
    }, move |ok| { if ok { pic.set_paintable(thumb(&out2, 960).as_ref()); pic.set_visible(true); status.set_text("Captured just now"); } else { status.set_text("Could not capture (needs sddm-greeter-qt6 and grim)"); } });
}
pub fn lock_page() -> gtk::Widget {
    let mins = |title: &'static str, sub: &'static str, key: &'static str, d: f64| w(&spin_row(title, Some(sub), 0.0, 120.0, 1.0, 0, idle_get(key, d), move |v| { idle_set(key, v); restart_idle(); changed(); }));
    let (lock_pv, lock_pic) = lock_preview(); let has_wp = !wallpaper().is_empty();
    let wall = switch_row("Show the wallpaper", Some("Off = plain theme colour"), json_file(&app_file())["lock_wallpaper"].as_bool().unwrap_or(true), move |on| { json_set(&app_file(), "lock_wallpaper", serde_json::json!(on)); lock_write(); lock_pic.set_visible(on && has_wp); changed(); });
    let login_pic = gtk::Picture::new(); login_pic.set_content_fit(gtk::ContentFit::Cover); let shot = format!("{}/.cache/niri-rust/sddm-preview.png", home()); let have = std::path::Path::new(&shot).exists(); if have { login_pic.set_paintable(thumb(&shot, 960).as_ref()); }
    let status = gtk::Label::builder().label(if have { "Last capture" } else { "No capture yet, press Capture" }).xalign(0.0).margin_start(12).margin_bottom(8).css_classes(["dim-label"]).build();
    let login_pv = frame(&login_pic); let (lp, st2) = (login_pic.clone(), status.clone());
    lock_write();
    page(&[group("When idle", Some("Minutes of no activity, 0 = never"), &[&mins("Lock the screen", "Ask for your password", "lock", 5.0), &mins("Turn the screen off", "Saves battery, wakes on any key", "screen_off", 10.0), &mins("Suspend", "Sleep the whole computer", "suspend", 0.0)]),
        group("Lock screen", Some("Colours follow the theme and accent"), &[&lock_pv, &w(&wall), &w(&action_row("Lock now", Some("See how it looks"), "Lock", || spawn(&["hyprlock"])))]),
        group("Login screen", Some("SDDM, the screen you see after boot. Uses your scheme, accent and wallpaper."), &[
            &login_pv, &row_of(&status), &w(&action_row("Capture the login screen", Some("Runs the real login screen for a few seconds and takes a screenshot"), "Capture", move || login_capture(lp.clone(), st2.clone()))),
            &w(&action_row("Install or update the login theme", Some("Asks for your administrator password"), "Install", sddm_install)),
            &w(&action_row("Go back to the previous login theme", None, "Restore", || { spawn(&["pkexec", "rm", "-f", "/etc/sddm.conf.d/zz-niri-rust.conf"]); toast("Waiting for administrator approval…"); }))]),
        group("Idle service", None, &[&w(&action_row("Restart idle service", Some("If locking or sleeping does not trigger"), "Restart", || { restart_idle(); toast("Idle service restarted"); }))])])
}
