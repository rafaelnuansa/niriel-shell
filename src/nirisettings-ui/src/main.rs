//! Niriel: a GTK4/libadwaita app that edits ~/.config/niri/config.kdl (niri live-reloads it).
//! Every change is validated with `niri validate` and rolled back if invalid. usage: nirisettings [page]
mod util; mod pages1; mod pages2; mod pages3; mod pages4; mod pages5; mod pages6; mod pages7;
use gtk4 as gtk; use gtk::prelude::*; use libadwaita as adw; use adw::prelude::*;
use util::*;

const PALETTE_DARK: &str = "
@define-color accent_bg_color #6750a4; @define-color accent_fg_color #ffffff; @define-color accent_color #d0bcff;
@define-color window_bg_color #1e1e20; @define-color window_fg_color #f2f2f7;
@define-color view_bg_color #1e1e20; @define-color card_bg_color #2a2a2d; @define-color card_fg_color #f2f2f7;
@define-color headerbar_bg_color #1e1e20; @define-color headerbar_fg_color #f2f2f7; @define-color headerbar_border_color transparent;
@define-color sidebar_bg_color #28282b; @define-color popover_bg_color #2a2a2d;
@define-color ns_sel #4a4458; @define-color ns_sel_fg #eaddff; @define-color ns_chip #38383c; @define-color ns_col #2a2a2d; @define-color ns_ring #d0bcff; @define-color ns_hover #343437;
";
const PALETTE_LIGHT: &str = "
@define-color accent_bg_color #6750a4; @define-color accent_fg_color #ffffff; @define-color accent_color #6750a4;
@define-color window_bg_color #f5f5f7; @define-color window_fg_color #1d1d1f;
@define-color view_bg_color #ffffff; @define-color card_bg_color #ffffff; @define-color card_fg_color #1d1d1f;
@define-color headerbar_bg_color #f5f5f7; @define-color headerbar_fg_color #1d1d1f; @define-color headerbar_border_color transparent;
@define-color sidebar_bg_color #e9e9ec; @define-color popover_bg_color #ffffff;
@define-color ns_sel #e8def8; @define-color ns_sel_fg #1d192b; @define-color ns_chip #e3e3e8; @define-color ns_col #ffffff; @define-color ns_ring #6750a4; @define-color ns_hover #ededf0;
";
const CSS: &str = "
.sidebar-pane { background: @sidebar_bg_color; }
.sidebar-list { background: transparent; padding: 4px 10px 10px 10px; }
.sidebar-list row { border-radius: 8px; padding: 0 2px; margin: 1px 0; }
.sidebar-list row:hover:not(:selected) { background: alpha(@window_fg_color, 0.06); }
headerbar { box-shadow: none; border-bottom: 1px solid alpha(@window_fg_color, 0.08); }
.boxed-list, list.boxed-list { border-radius: 10px; box-shadow: none; border: 1px solid alpha(@window_fg_color, 0.09); }
.card { box-shadow: none; border: 1px solid alpha(@window_fg_color, 0.09); }
button { box-shadow: none; }
.sidebar-list row:selected { background: @accent_bg_color; color: #ffffff; }
.sidebar-list row:selected label { color: #ffffff; }
.sec-head { font-size: 11px; font-weight: 600; opacity: 0.5; margin: 16px 10px 4px 10px; }
.tile-icon { min-width: 26px; min-height: 26px; border-radius: 7px; background: #8e8e93; }
.tile-icon label { color: #ffffff; }
.tile-glyph { font-family: 'Material Symbols Rounded'; font-size: 18px; min-width: 28px; min-height: 28px; padding: 0; margin: 0; }
.tile-icon image { color: #ffffff; }
.sec-0a84ff { background: #0a84ff; } .sec-bf5af2 { background: #bf5af2; } .sec-ff9f0a { background: #ff9f0a; } .sec-8e8e93 { background: #8e8e93; }
.page-title { font-size: 22px; font-weight: 700; margin: 18px 24px 2px 24px; }
.thumb { border-radius: 16px; padding: 0; background: @card_bg_color; }
.thumb.current { outline: 3px solid @ns_ring; outline-offset: -3px; }
.thumb:hover { background: @ns_hover; }
.keycap { background: @ns_chip; border-radius: 10px; padding: 4px 10px; font-weight: bold; color: @ns_sel_fg; }
.hero { font-size: 22px; font-weight: bold; }
.col { background: @ns_col; border-radius: 18px; padding: 10px; min-height: 140px; }
.chip { background: @ns_chip; border-radius: 12px; padding: 6px 8px; }
.chip.drop { outline: 2px solid @ns_ring; }
.scale-card { border-radius: 14px; padding: 10px 6px; background: @ns_chip; border: 2px solid transparent; box-shadow: none; }
.scale-card:checked { border-color: @ns_ring; background: @ns_sel; }
.swatch { border-radius: 999px; min-width: 34px; min-height: 34px; padding: 0; border: 3px solid transparent; }
.swatch:checked { border-color: @window_fg_color; }
";
thread_local! { static PROV: std::cell::RefCell<Option<gtk::CssProvider>> = std::cell::RefCell::new(None); }
/// Switch the app between the dark and light Material palette (and tell GTK apps via gsettings).
pub fn apply_scheme(light: bool) {
    adw::StyleManager::default().set_color_scheme(if light { adw::ColorScheme::ForceLight } else { adw::ColorScheme::ForceDark });
    PROV.with(|p| { let mut p = p.borrow_mut(); let prov = p.get_or_insert_with(|| { let n = gtk::CssProvider::new(); gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(), &n, gtk::STYLE_PROVIDER_PRIORITY_USER); n });
        let acc = accent(); let pal = if light { PALETTE_LIGHT.replace("#6750a4", &acc).replace("#e8def8", &mix(&acc, "#ffffff", 0.82)) }
            else { PALETTE_DARK.replace("#6750a4", &acc).replace("#d0bcff", &mix(&acc, "#ffffff", 0.6)).replace("#4a4458", &mix(&acc, "#141218", 0.7)).replace("#eaddff", &mix(&acc, "#ffffff", 0.88)) };
        prov.load_from_data(&format!("{pal}{CSS}")); });
}


// ---------- Apply / Cancel / Default ----------
// Edits are written live (niri reloads on save). Apply keeps them, Cancel restores the files as they were
// at start-up or at the last Apply, Default loads the shipped config.
fn managed() -> Vec<(String, Option<&'static str>)> {
    let h = home(); let f = |p: &str| format!("{h}/.config/{p}");
    vec![(cfg(), Some(include_str!("../../../config/niri/config.kdl"))), (bar_cfg(), Some(include_str!("../../../config/waybar/config.jsonc"))),
         (bar_css(), Some(include_str!("../../../config/waybar/style.css"))), (f("fuzzel/fuzzel.ini"), Some(include_str!("../../../config/fuzzel/fuzzel.ini"))),
         (f("fuzzel/fuzzel_theme.ini"), Some(include_str!("../../../config/fuzzel/fuzzel_theme.ini"))), (f("mako/config"), None), (f("kitty/kitty.conf"), None),
         (f("wbpanel/config.json"), None), (app_file(), None)]
}
fn snapshot() -> Vec<(String, Option<String>)> { managed().into_iter().map(|(p, _)| { let t = std::fs::read_to_string(&p).ok(); (p, t) }).collect() }
fn put(path: &str, text: Option<&str>) { match text { Some(t) => { let _ = std::fs::write(path, t); } None => { let _ = std::fs::remove_file(path); } } }

type Build = fn() -> gtk::Widget;
/// Material Symbols name for a page, so every sidebar icon has the same weight and size
fn symbol(key: &str) -> &'static str {
    match key { "network" => "wifi", "bluetooth" => "bluetooth", "display" => "desktop_windows", "sound" => "volume_up", "power" => "battery_full", "input" => "mouse", "appearance" => "palette", "wallpaper" => "wallpaper",
        "glass" => "blur_on", "fonts" => "text_fields", "icons" => "category", "layout" => "grid_view", "bar" => "dock_to_bottom", "dock" => "apps", "launcher" => "search", "notify" => "notifications",
        "behavior" => "tune", "shortcuts" => "keyboard", "startup" => "play_circle", "datetime" => "schedule", "lock" => "lock", "system" => "settings", _ => "info" }
}
/// sidebar section and its macOS-style tile colour for a page key
fn section(key: &str) -> (&'static str, &'static str) {
    match key {
        "network" | "bluetooth" | "display" | "sound" | "power" | "input" => ("Connectivity & devices", "#0a84ff"),
        "appearance" | "wallpaper" | "glass" | "fonts" | "icons" | "layout" => ("Look & feel", "#bf5af2"),
        "bar" | "dock" | "launcher" | "notify" | "behavior" | "shortcuts" | "startup" => ("Desktop", "#ff9f0a"),
        _ => ("System", "#8e8e93"),
    }
}
const PAGES: &[(&str, &str, &str, Build)] = &[
    ("network", "Network", "network-wireless-symbolic", pages4::network_page),
    ("bluetooth", "Bluetooth", "bluetooth-symbolic", pages4::bluetooth_page),
    ("display", "Displays", "video-display-symbolic", pages2::display_page),
    ("sound", "Sound", "audio-volume-high-symbolic", pages7::sound_page),
    ("power", "Power", "battery-symbolic", pages7::power_page),
    ("input", "Mouse & keyboard", "input-mouse-symbolic", pages1::input_page),
    ("appearance", "Appearance", "preferences-desktop-appearance-symbolic", pages1::appearance),
    ("wallpaper", "Wallpaper", "preferences-desktop-wallpaper-symbolic", pages2::wallpaper_page),
    ("glass", "Glass & blur", "weather-fog-symbolic", pages1::glass_page),
    ("fonts", "Fonts", "font-x-generic-symbolic", pages1::fonts_page),
    ("icons", "Icons & cursor", "applications-graphics-symbolic", pages5::icons_page),
    ("layout", "Layout", "view-grid-symbolic", pages1::layout_page),
    ("bar", "Top bar", "view-list-symbolic", pages3::bar_page),
    ("dock", "Dock", "view-app-grid-symbolic", pages6::dock_page),
    ("launcher", "App launcher", "system-search-symbolic", pages1::launcher_page),
    ("notify", "Notifications", "preferences-system-notifications-symbolic", pages4::notify_page),
    ("behavior", "Behavior", "preferences-system-symbolic", pages1::behavior_page),
    ("shortcuts", "Shortcuts", "input-keyboard-symbolic", pages1::shortcuts_page),
    ("startup", "Startup apps", "system-run-symbolic", pages1::startup_page),
    ("datetime", "Date & language", "preferences-system-time-symbolic", pages5::datetime_page),
    ("lock", "Lock & screensaver", "system-lock-screen-symbolic", pages5::lock_page),
    ("system", "System", "emblem-system-symbolic", pages1::system_page),
    ("about", "About", "help-about-symbolic", pages1::about_page),
];

fn collect_rows(w: &gtk::Widget, page: &str, idx: usize, out: &mut Vec<(String, String, usize)>) {
    if let Some(r) = w.downcast_ref::<adw::PreferencesRow>() { let t = r.title().to_string(); if !t.is_empty() { let sub = w.downcast_ref::<adw::ActionRow>().and_then(|a| a.subtitle()).map(|s| s.to_string()).unwrap_or_default(); out.push((t, sub, idx)); } }
    let _ = page; let mut c = w.first_child(); while let Some(x) = c { collect_rows(&x, page, idx, out); c = x.next_sibling(); }
}

fn main() {
    if std::env::var_os("GSK_RENDERER").is_none() { std::env::set_var("GSK_RENDERER", "cairo"); } // software renderer: ~3x less memory for a settings window
    let start = std::env::args().nth(1).unwrap_or("appearance".into());
    if start == "--apply-theme" { adw::init().expect("libadwaita"); pages1::apply_theme(); return; } // for scripts: re-push scheme + accent to every surface
    let app = adw::Application::builder().application_id("local.nirisettings").flags(gtk::gio::ApplicationFlags::NON_UNIQUE).build();
    app.connect_activate(move |app| {
        apply_scheme(json_file(&app_file())["scheme"].as_str() == Some("light"));
        let win = adw::ApplicationWindow::builder().application(app).title("Niriel").default_width(1000).default_height(700).build();
        let overlay = adw::ToastOverlay::new(); set_toast(overlay.clone());
        let stack = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).hexpand(true).build();
        let side = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::Single).build(); side.add_css_class("sidebar-list");
        let search = gtk::SearchEntry::builder().placeholder_text("Search settings").margin_start(14).margin_end(14).margin_top(10).margin_bottom(4).build();
        let title = gtk::Label::builder().label("Niriel").xalign(0.0).margin_start(22).margin_top(10).margin_bottom(2).build(); title.add_css_class("hero");
        let heading = gtk::Label::builder().xalign(0.0).build(); heading.add_css_class("page-title"); stack.set_vexpand(true);
        // pages are built when first opened, so start-up stays light
        let built = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashSet::<&str>::new()));
        for (key, name, icon, _) in PAGES {
            let h = gtk::Box::builder().spacing(12).margin_top(6).margin_bottom(6).margin_start(6).margin_end(12).build(); let tile = gtk::Box::builder().halign(gtk::Align::Center).valign(gtk::Align::Center).width_request(28).height_request(28).build(); tile.add_css_class("tile-icon"); tile.add_css_class(&format!("sec-{}", section(key).1.trim_start_matches('#'))); let _ = icon; let im = gtk::Label::new(Some(symbol(key))); im.add_css_class("tile-glyph"); im.set_xalign(0.5); im.set_yalign(0.5); im.set_halign(gtk::Align::Center); im.set_valign(gtk::Align::Center); im.set_hexpand(false); tile.set_hexpand(false); tile.append(&im); h.append(&tile); h.append(&gtk::Label::builder().label(*name).xalign(0.0).build());
            let row = gtk::ListBoxRow::builder().child(&h).build(); row.set_widget_name(key); side.append(&row);
        }
        side.set_header_func(|row, before| { let sec = section(&row.widget_name()).0; if before.map(|b| section(&b.widget_name()).0 != sec).unwrap_or(true) { let l = gtk::Label::builder().label(sec).xalign(0.0).build(); l.add_css_class("sec-head"); row.set_header(Some(&l)); } else { row.set_header(gtk::Widget::NONE); } });
        { let (stack, built, heading) = (stack.clone(), built.clone(), heading.clone()); side.connect_row_selected(move |_, r| { let Some(r) = r else { return }; let k = r.widget_name(); if let Some(p) = PAGES.iter().find(|p| p.0 == k.as_str()) { heading.set_label(p.1); }
            if let Some(p) = PAGES.iter().find(|p| p.0 == k.as_str()) { if built.borrow_mut().insert(p.0) { stack.add_named(&(p.3)(), Some(p.0)); } stack.set_visible_child_name(p.0); } }); }
        // search: build the pages once, collect every row title, list matches; picking one opens its page
        let results = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).margin_start(16).margin_end(16).margin_top(12).margin_bottom(16).build(); results.add_css_class("boxed-list");
        stack.add_named(&gtk::ScrolledWindow::builder().child(&results).build(), Some("search"));
        let index: std::rc::Rc<std::cell::RefCell<Vec<(String, String, usize)>>> = Default::default();
        { let (stack, built, side, results, index) = (stack.clone(), built.clone(), side.clone(), results.clone(), index.clone());
          search.connect_search_changed(move |e| { let q = e.text().to_lowercase(); let q = q.trim().to_string();
            if q.is_empty() { if let Some(r) = side.selected_row() { stack.set_visible_child_name(&r.widget_name()); } return; }
            if index.borrow().is_empty() { let mut idx = index.borrow_mut();
                for (i, p) in PAGES.iter().enumerate() { idx.push((p.1.to_string(), String::new(), i)); if matches!(p.0, "wallpaper") { continue; }
                    if built.borrow_mut().insert(p.0) { stack.add_named(&(p.3)(), Some(p.0)); } if let Some(pg) = stack.child_by_name(p.0) { collect_rows(&pg, p.1, i, &mut idx); } } }
            while let Some(c) = results.first_child() { results.remove(&c); }
            for (t, sub, i) in index.borrow().iter().filter(|(t, s, i)| format!("{t} {s} {}", PAGES[*i].1).to_lowercase().contains(&q)).take(40) {
                let r = adw::ActionRow::builder().title(gtk::glib::markup_escape_text(t)).subtitle(gtk::glib::markup_escape_text(&format!("{}{}", PAGES[*i].1, if sub.is_empty() { String::new() } else { format!("  ·  {sub}") }))).activatable(true).build(); r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
                let (side, search, i) = (side.clone(), e.clone(), *i); r.connect_activated(move |_| { search.set_text(""); side.select_row(side.row_at_index(i as i32).as_ref()); }); results.append(&r); }
            stack.set_visible_child_name("search"); }); }
        side.select_row(side.row_at_index(PAGES.iter().position(|p| p.0 == start).unwrap_or(0) as i32).as_ref());
        let left = gtk::Box::builder().orientation(gtk::Orientation::Vertical).width_request(240).build(); left.add_css_class("sidebar-pane"); left.append(&search); left.append(&gtk::ScrolledWindow::builder().child(&side).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build());
        let body = gtk::Box::new(gtk::Orientation::Horizontal, 0); body.append(&left); body.append(&gtk::Separator::new(gtk::Orientation::Vertical)); let right = gtk::Box::new(gtk::Orientation::Vertical, 0); right.set_hexpand(true); right.append(&heading); right.append(&stack); body.append(&right); overlay.set_child(Some(&body));
        let snap = std::rc::Rc::new(std::cell::RefCell::new(snapshot()));
        // rebuild every page so the controls show the files as they are now
        let refresh = { let (stack, built, side, index) = (stack.clone(), built.clone(), side.clone(), index.clone()); std::rc::Rc::new(move || {
            let keep = side.selected_row(); let mut c = stack.first_child();
            while let Some(x) = c { c = x.next_sibling(); if stack.page(&x).name().map(|n| n != "search").unwrap_or(false) { stack.remove(&x); } }
            built.borrow_mut().clear(); index.borrow_mut().clear(); side.unselect_all(); side.select_row(keep.as_ref()); }) };
        let (cancel, apply, default) = (gtk::Button::with_label("Cancel"), gtk::Button::with_label("Apply"), gtk::Button::with_label("Default"));
        apply.add_css_class("suggested-action"); default.add_css_class("destructive-action");
        { let (win, snap) = (win.clone(), snap.clone()); cancel.connect_clicked(move |_| { for (p, t) in snap.borrow().iter() { put(p, t.as_deref()); } pages3::restart_bar(); win.close(); }); }
        { let snap = snap.clone(); apply.connect_clicked(move |_| { *snap.borrow_mut() = snapshot(); toast("Applied"); }); }
        { let (win, refresh) = (win.clone(), refresh.clone()); default.connect_clicked(move |_| {
            let d = adw::AlertDialog::new(Some("Restore default settings?"), Some("Niri, bar and launcher settings go back to the shipped defaults. Cancel undoes this until you press Apply."));
            d.add_responses(&[("no", "Keep current"), ("yes", "Restore defaults")]); d.set_response_appearance("yes", adw::ResponseAppearance::Destructive);
            let refresh = refresh.clone(); d.connect_response(None, move |_, r| { if r != "yes" { return; }
                for (p, def) in managed() { put(&p, def); } pages3::restart_bar(); refresh(); toast("Defaults loaded: Apply to keep, Cancel to undo"); });
            d.present(Some(&win)); }); }
        let actions = gtk::Box::builder().spacing(8).margin_top(8).margin_bottom(8).margin_start(14).margin_end(14).build();
        actions.append(&default); actions.append(&gtk::Box::builder().hexpand(true).build()); actions.append(&cancel); actions.append(&apply);
        { let (snap, closing) = (snap.clone(), std::rc::Rc::new(std::cell::Cell::new(false)));
          win.connect_close_request(move |w| {
            if closing.get() || snap.borrow().iter().all(|(p, t)| std::fs::read_to_string(p).ok() == *t) { return gtk::glib::Propagation::Proceed; }
            let d = adw::AlertDialog::new(Some("Keep your changes?"), Some("They are already active, but not applied yet. Discard puts everything back."));
            d.add_responses(&[("discard", "Discard"), ("keep", "Apply")]); d.set_response_appearance("keep", adw::ResponseAppearance::Suggested); d.set_default_response(Some("keep"));
            let (w2, snap, closing) = (w.clone(), snap.clone(), closing.clone());
            d.connect_response(None, move |_, r| { if r == "discard" { for (p, t) in snap.borrow().iter() { put(p, t.as_deref()); } pages3::restart_bar(); } closing.set(true); w2.close(); });
            d.present(Some(w)); gtk::glib::Propagation::Stop }); }
        let tv = adw::ToolbarView::new(); tv.add_bottom_bar(&actions); tv.add_top_bar(&adw::HeaderBar::builder().title_widget(&gtk::Label::new(Some("Niriel"))).build()); tv.set_content(Some(&overlay)); win.set_content(Some(&tv)); win.present();
        gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(1200), || READY.with(|r| r.set(true)));
    });
    app.run_with_args::<&str>(&[]);
}
