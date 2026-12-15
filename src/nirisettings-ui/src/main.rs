//! Niriel: a GTK4/libadwaita app that edits ~/.config/niri/config.kdl (niri live-reloads it).
//! Every change is validated with `niri validate` and rolled back if invalid. usage: nirisettings [page]
mod util; mod pages1; mod pages2; mod pages3; mod pages4; mod pages5; mod pages6; mod pages7; mod pages8; mod defaults; mod previews;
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
.ov-card { background: @card_bg_color; border: 1px solid alpha(@window_fg_color, 0.09); padding: 14px 10px; }
.gauge-pct { font-size: 20px; font-weight: 700; }
.ov-hero { border-radius: 22px; }
.ov-hero-base { background: linear-gradient(135deg, @accent_bg_color, shade(@accent_bg_color, 0.45)); }
.ov-scrim { background: linear-gradient(90deg, alpha(black, 0.65), alpha(black, 0.05)); }
.ov-hero label { color: #ffffff; }
.ov-greet { font-size: 30px; font-weight: 800; }
.ov-sub { font-size: 14px; opacity: 0.85; }
.avatar { border-radius: 999px; border: 3px solid alpha(white, 0.85); }
.sec-30d158 { background: #30d158; }
";
thread_local! { static PROV: std::cell::RefCell<Option<gtk::CssProvider>> = std::cell::RefCell::new(None); }
/// Switch the app between the dark and light Material palette (and tell GTK apps via gsettings).
pub fn apply_scheme(light: bool) {
    adw::StyleManager::default().set_color_scheme(if light { adw::ColorScheme::ForceLight } else { adw::ColorScheme::ForceDark });
    PROV.with(|p| { let mut p = p.borrow_mut(); let prov = p.get_or_insert_with(|| { let n = gtk::CssProvider::new(); gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(), &n, gtk::STYLE_PROVIDER_PRIORITY_USER); n });
        let pal = gtk_palette(&accent(), light);
        prov.load_from_data(&format!("{pal}{CSS}{}", pages8::ui_css())); });
}


type Build = fn() -> gtk::Widget;
/// Material Symbols name for a page, so every sidebar icon has the same weight and size
fn symbol(key: &str) -> &'static str {
    match key { "overview" => "home", "profile" => "account_circle", "niriel" => "display_settings", "network" => "wifi", "bluetooth" => "bluetooth", "display" => "desktop_windows", "sound" => "volume_up", "power" => "battery_full", "input" => "mouse", "appearance" => "palette", "wallpaper" => "wallpaper",
        "glass" => "blur_on", "fonts" => "text_fields", "icons" => "category", "layout" => "grid_view", "bar" => "dock_to_bottom", "modules" => "widgets", "dock" => "apps", "launcher" => "search", "notify" => "notifications",
        "behavior" => "tune", "shortcuts" => "keyboard", "startup" => "play_circle", "datetime" => "schedule", "lock" => "lock", "system" => "settings", _ => "info" }
}
/// sidebar section and its macOS-style tile colour for a page key
fn section(key: &str) -> (&'static str, &'static str) {
    match key {
        "overview" | "profile" => ("Niriel", "#30d158"),
        "network" | "bluetooth" | "display" | "sound" | "power" | "input" => ("Connectivity & devices", "#0a84ff"),
        "appearance" | "wallpaper" | "glass" | "fonts" | "icons" | "layout" => ("Look & feel", "#bf5af2"),
        "bar" | "modules" | "dock" | "launcher" | "notify" | "behavior" | "shortcuts" | "startup" => ("Desktop", "#ff9f0a"),
        _ => ("System", "#8e8e93"),
    }
}
const PAGES: &[(&str, &str, &str, Build)] = &[
    ("overview", "Overview", "view-grid-symbolic", pages8::overview_page),
    ("profile", "Profile", "avatar-default-symbolic", pages8::profile_page),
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
    ("modules", "Modules", "view-list-symbolic", pages3::modules_page),
    ("dock", "Dock", "view-app-grid-symbolic", pages6::dock_page),
    ("launcher", "App launcher", "system-search-symbolic", pages1::launcher_page),
    ("notify", "Notifications", "preferences-system-notifications-symbolic", pages4::notify_page),
    ("behavior", "Behavior", "preferences-system-symbolic", pages1::behavior_page),
    ("shortcuts", "Shortcuts", "input-keyboard-symbolic", pages1::shortcuts_page),
    ("startup", "Startup apps", "system-run-symbolic", pages1::startup_page),
    ("datetime", "Date & language", "preferences-system-time-symbolic", pages5::datetime_page),
    ("lock", "Lock & screensaver", "system-lock-screen-symbolic", pages5::lock_page),
    ("system", "System", "emblem-system-symbolic", pages1::system_page),
    ("niriel", "Niriel settings", "preferences-system-symbolic", pages8::niriel_page),
    ("about", "About", "help-about-symbolic", pages1::about_page),
];

/// a page, with a reset-to-default button on each row for the pages that edit config files
fn build_page(p: &(&'static str, &'static str, &'static str, Build)) -> gtk::Widget {
    if matches!(p.0, "appearance" | "glass" | "fonts" | "icons" | "layout" | "bar" | "modules" | "dock" | "launcher" | "notify" | "behavior" | "input" | "lock" | "niriel") { defaults::build(p.3) } else { (p.3)() }
}

fn collect_rows(w: &gtk::Widget, page: &str, idx: usize, out: &mut Vec<(String, String, usize)>) {
    if let Some(r) = w.downcast_ref::<adw::PreferencesRow>() { let t = r.title().to_string(); if !t.is_empty() { let sub = w.downcast_ref::<adw::ActionRow>().and_then(|a| a.subtitle()).map(|s| s.to_string()).unwrap_or_default(); out.push((t, sub, idx)); } }
    let _ = page; let mut c = w.first_child(); while let Some(x) = c { collect_rows(&x, page, idx, out); c = x.next_sibling(); }
}

fn main() {
    if std::env::var_os("GSK_RENDERER").is_none() { std::env::set_var("GSK_RENDERER", "cairo"); } // software renderer: ~3x less memory for a settings window
    let start = std::env::args().nth(1).unwrap_or_else(pages8::start_page);
    if start == "--apply-bar" { pages3::apply_ws(); return; }
    if start == "--apply-theme" { adw::init().expect("libadwaita"); pages1::apply_theme(); return; } // for scripts: re-push scheme + accent to every surface
    let app = adw::Application::builder().application_id("local.nirisettings").flags(gtk::gio::ApplicationFlags::NON_UNIQUE).build();
    app.connect_activate(move |app| {
        apply_scheme(json_file(&app_file())["scheme"].as_str() == Some("light"));
        gtk::Window::set_default_icon_name("niriel");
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
        { let (stack, built, heading) = (stack.clone(), built.clone(), heading.clone()); side.connect_row_selected(move |_, r| { let Some(r) = r else { return }; let k = r.widget_name().to_string(); if let Some(p) = PAGES.iter().find(|p| p.0 == k.as_str()) { heading.set_label(p.1); }
            if let Some(p) = PAGES.iter().find(|p| p.0 == k.as_str()) { if built.borrow_mut().insert(p.0) { stack.add_named(&build_page(p), Some(p.0)); } stack.set_visible_child_name(p.0); later("lastpage", 800, move || json_set(&app_file(), "last_page", serde_json::json!(k.as_str()))); } }); }
        // search: build the pages once, collect every row title, list matches; picking one opens its page
        let results = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(18).margin_start(24).margin_end(24).margin_top(12).margin_bottom(24).build();
        stack.add_named(&gtk::ScrolledWindow::builder().child(&adw::Clamp::builder().maximum_size(1400).tightening_threshold(1000).child(&results).build()).hscrollbar_policy(gtk::PolicyType::Never).build(), Some("search"));
        let index: std::rc::Rc<std::cell::RefCell<Vec<(String, String, usize)>>> = Default::default();
        { let (stack, built, side, results, index) = (stack.clone(), built.clone(), side.clone(), results.clone(), index.clone());
          search.connect_search_changed(move |e| { let q = e.text().to_lowercase(); let q = q.trim().to_string();
            if q.is_empty() { if let Some(r) = side.selected_row() { stack.set_visible_child_name(&r.widget_name()); } return; }
            if index.borrow().is_empty() { let mut idx = index.borrow_mut();
                for (i, p) in PAGES.iter().enumerate() { if matches!(p.0, "wallpaper" | "overview") { continue;  }
                    match stack.child_by_name(p.0) { Some(pg) => collect_rows(&pg, p.1, i, &mut idx), None => { let pg = (p.3)(); collect_rows(&pg, p.1, i, &mut idx); } } } } // pages not opened yet are built only to read their rows, then freed
            while let Some(c) = results.first_child() { results.remove(&c); }
            // one group per menu, titled with its sidebar section and page
            let open = |side: &gtk::ListBox, search: &gtk::SearchEntry, i: usize| { let (side, search) = (side.clone(), search.clone()); move |_: &adw::ActionRow| { search.set_text(""); side.select_row(side.row_at_index(i as i32).as_ref()); } };
            let mut any = false;
            for (i, p) in PAGES.iter().enumerate() {
                let hits: Vec<_> = index.borrow().iter().filter(|(t, s, j)| *j == i && format!("{t} {s}").to_lowercase().contains(&q)).cloned().collect();
                let name_hit = p.1.to_lowercase().contains(&q) || section(p.0).0.to_lowercase().contains(&q);
                if hits.is_empty() && !name_hit { continue; }
                any = true; let g = adw::PreferencesGroup::builder().title(format!("{}  ›  {}", section(p.0).0, p.1)).build();
                if hits.is_empty() || name_hit { let r = adw::ActionRow::builder().title(format!("Open {}", p.1)).activatable(true).build(); r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic")); r.connect_activated(open(&side, e, i)); g.add(&r); }
                for (t, sub, _) in hits.iter().take(12) {
                    let r = adw::ActionRow::builder().title(gtk::glib::markup_escape_text(t)).activatable(true).build(); if !sub.is_empty() { r.set_subtitle(&gtk::glib::markup_escape_text(sub)); }
                    r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic")); r.connect_activated(open(&side, e, i)); g.add(&r); }
                results.append(&g); }
            if !any { results.append(&adw::StatusPage::builder().title("No results").description(format!("Nothing matches “{q}”")).icon_name("system-search-symbolic").build()); }
            stack.set_visible_child_name("search"); }); }
        { let side = side.clone(); set_goto(std::rc::Rc::new(move |k| { if let Some(i) = PAGES.iter().position(|p| p.0 == k) { side.select_row(side.row_at_index(i as i32).as_ref()); } })); }
        side.select_row(side.row_at_index(PAGES.iter().position(|p| p.0 == start).unwrap_or(0) as i32).as_ref());
        let left = gtk::Box::builder().orientation(gtk::Orientation::Vertical).width_request(240).build(); left.add_css_class("sidebar-pane"); left.append(&search); left.append(&gtk::ScrolledWindow::builder().child(&side).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build());
        let body = gtk::Box::new(gtk::Orientation::Horizontal, 0); body.append(&left); body.append(&gtk::Separator::new(gtk::Orientation::Vertical)); let right = gtk::Box::new(gtk::Orientation::Vertical, 0); right.set_hexpand(true); right.append(&heading); right.append(&stack); body.append(&right); overlay.set_child(Some(&body));
        // narrow windows: the sidebar hides behind a button in the header, and picking a page closes it
        let sep = body.first_child().and_then(|c| c.next_sibling()).unwrap(); let narrow = std::rc::Rc::new(std::cell::Cell::new(false));
        let menu_btn = gtk::ToggleButton::builder().icon_name("sidebar-show-symbolic").tooltip_text("Pages").visible(false).build();
        { let (l, sp) = (left.clone(), sep.clone()); menu_btn.connect_toggled(move |b| { l.set_visible(b.is_active()); sp.set_visible(b.is_active()); }); }
        { let (b, n) = (menu_btn.clone(), narrow.clone()); side.connect_row_activated(move |_, _| { if n.get() { b.set_active(false); } }); }
        let bp = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 780sp").unwrap());
        { let (l, sp, b, n) = (left.clone(), sep.clone(), menu_btn.clone(), narrow.clone()); bp.connect_apply(move |_| { n.set(true); b.set_visible(true); b.set_active(false); l.set_visible(false); sp.set_visible(false); }); }
        { let (l, sp, b, n) = (left.clone(), sep.clone(), menu_btn.clone(), narrow.clone()); bp.connect_unapply(move |_| { n.set(false); b.set_visible(false); l.set_visible(true); sp.set_visible(true); }); }
        win.add_breakpoint(bp); win.set_width_request(360);
        let tv = adw::ToolbarView::new(); let brand = gtk::Box::builder().spacing(8).build(); let logo = gtk::Image::from_icon_name("niriel"); logo.set_pixel_size(20); brand.append(&logo); brand.append(&gtk::Label::builder().label("Niriel").css_classes(["heading"]).build());
        let hb = adw::HeaderBar::builder().title_widget(&brand).build(); hb.pack_start(&menu_btn); tv.add_top_bar(&hb); tv.set_content(Some(&overlay)); win.set_content(Some(&tv)); win.present();
        gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(1200), || READY.with(|r| r.set(true)));
    });
    app.run_with_args::<&str>(&[]);
}
