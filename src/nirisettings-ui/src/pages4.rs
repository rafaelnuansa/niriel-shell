//! Network, Bluetooth and Notifications pages. Slow commands (nmcli scans, bluetoothctl) run off the UI thread.
use crate::util::*;
use adw::prelude::*;
use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use std::cell::RefCell;
use std::rc::Rc;

/// A preferences group whose rows can be swapped out (for lists that refresh).
pub struct Live { pub grp: adw::PreferencesGroup, rows: RefCell<Vec<gtk::Widget>> }
impl Live {
    pub fn new(title: &str, desc: Option<&str>) -> Rc<Self> { let g = adw::PreferencesGroup::builder().title(title).build(); if let Some(d) = desc { g.set_description(Some(d)); } Rc::new(Live { grp: g, rows: RefCell::new(vec![]) }) }
    pub fn set(&self, rows: Vec<gtk::Widget>) { for r in self.rows.borrow_mut().drain(..) { self.grp.remove(&r); } for r in &rows { self.grp.add(r); } *self.rows.borrow_mut() = rows; }
}
pub fn bg<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static, then: impl FnOnce(T) + 'static) { gtk::glib::spawn_future_local(async move { if let Ok(v) = gtk::gio::spawn_blocking(job).await { then(v); } }); }
fn busy(msg: &str) -> gtk::Widget { w(&ar(msg, None)) }

/// nmcli -t output: fields split on ':' with '\:' as an escaped colon.
fn terse(l: &str) -> Vec<String> {
    let (mut out, mut cur, mut it) = (vec![], String::new(), l.chars());
    while let Some(c) = it.next() { match c { '\\' => { if let Some(n) = it.next() { cur.push(n); } } ':' => out.push(std::mem::take(&mut cur)), _ => cur.push(c) } }
    out.push(cur); out
}
fn signal_icon(s: u32) -> &'static str { match s { 80.. => "network-wireless-signal-excellent-symbolic", 55.. => "network-wireless-signal-good-symbolic", 30.. => "network-wireless-signal-ok-symbolic", _ => "network-wireless-signal-weak-symbolic" } }

// ---------- Network ----------
fn refresh_nets(nets: Rc<Live>, rescan: bool) {
    nets.set(vec![busy("Looking for networks…")]);
    bg(move || run(&["nmcli", "-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "dev", "wifi", "list", "--rescan", if rescan { "yes" } else { "auto" }]), move |out| {
        let known = run(&["nmcli", "-t", "-f", "NAME", "con", "show"]);
        let mut list: Vec<(bool, String, u32, String)> = vec![];
        for l in out.lines() { let f = terse(l); if f.len() < 4 || f[1].is_empty() { continue; } let (cur, ssid, sig, sec) = (f[0] == "*", f[1].clone(), f[2].parse().unwrap_or(0), f[3].clone());
            match list.iter_mut().find(|x| x.1 == ssid) { Some(x) => { if sig > x.2 { x.2 = sig; } x.0 |= cur; } None => list.push((cur, ssid, sig, sec)) } }
        list.sort_by(|a, b| b.0.cmp(&a.0).then(b.2.cmp(&a.2)));
        if list.is_empty() { nets.set(vec![busy("No networks found. Is Wi-Fi on?")]); return; }
        let rows = list.into_iter().map(|(cur, ssid, sig, sec)| {
            let r = ar(&gtk::glib::markup_escape_text(&ssid), Some(&format!("{}{} · {}%{}", if cur { "Connected · " } else { "" }, if sec.is_empty() { "Open" } else { &sec }, sig, if known.lines().any(|k| k == ssid) { " · saved" } else { "" })));
            r.add_prefix(&gtk::Image::from_icon_name(signal_icon(sig)));
            let b = gtk::Button::builder().label(if cur { "Disconnect" } else { "Connect" }).valign(gtk::Align::Center).build(); if !cur { b.add_css_class("suggested-action"); }
            let (nets, ssid2, saved, secure) = (nets.clone(), ssid.clone(), known.lines().any(|k| k == ssid), !sec.is_empty());
            b.connect_clicked(move |btn| {
                if cur { let s = ssid2.clone(); let n = nets.clone(); bg(move || run_ok(&["nmcli", "con", "down", &s]), move |_| refresh_nets(n, false)); return; }
                let go = { let (nets, s) = (nets.clone(), ssid2.clone()); move |pw: Option<String>| { toast("Connecting…"); let (n, s) = (nets.clone(), s.clone());
                    bg(move || { let mut a = vec!["nmcli".to_string(), "dev".into(), "wifi".into(), "connect".into(), s]; if let Some(p) = pw { a.push("password".into()); a.push(p); } let v: Vec<&str> = a.iter().map(|x| x.as_str()).collect(); run_ok(&v) },
                       move |ok| { toast(if ok { "Connected" } else { "Could not connect: check the password" }); refresh_nets(n, false); }); } };
                if saved || !secure { go(None); return; }
                let d = adw::AlertDialog::new(Some(&format!("Password for {ssid2}")), None); let e = gtk::PasswordEntry::builder().show_peek_icon(true).activates_default(true).build(); d.set_extra_child(Some(&e));
                d.add_responses(&[("cancel", "Cancel"), ("ok", "Connect")]); d.set_response_appearance("ok", adw::ResponseAppearance::Suggested); d.set_default_response(Some("ok"));
                let go = go.clone(); d.connect_response(None, move |_, r| if r == "ok" { go(Some(e.text().to_string())) }); d.present(Some(btn)); });
            r.add_suffix(&b); w(&r) }).collect(); nets.set(rows); });
}
fn refresh_status(st: Rc<Live>) {
    bg(|| (run(&["nmcli", "-t", "-f", "NAME,TYPE,DEVICE", "con", "show", "--active"]), run(&["sh", "-c", "ip -4 -o addr show scope global | awk '{print $2\" \"$4}'"])), move |(act, ips)| {
        let mut rows = vec![]; for l in act.lines() { let f = terse(l); if f.len() < 3 || f[1] == "loopback" || f[1].contains("bridge") { continue; }
            let ip = ips.lines().find(|i| i.starts_with(&f[2])).and_then(|i| i.split_whitespace().nth(1)).unwrap_or("");
            let r = ar(&f[0], Some(&format!("{} · {}{}", f[1].replace("802-11-wireless", "Wi-Fi").replace("802-3-ethernet", "Ethernet"), f[2], if ip.is_empty() { String::new() } else { format!(" · {ip}") })));
            r.add_prefix(&gtk::Image::from_icon_name(if f[1].contains("wireless") { "network-wireless-symbolic" } else { "network-wired-symbolic" })); rows.push(w(&r)); }
        if rows.is_empty() { rows.push(busy("Not connected")); } st.set(rows); });
}
pub fn network_page() -> gtk::Widget {
    let sw = switch_row("Wi-Fi", Some("Turn the wireless radio on or off"), run(&["nmcli", "radio", "wifi"]) == "enabled", |on| { run(&["nmcli", "radio", "wifi", if on { "on" } else { "off" }]); });
    let (st, nets) = (Live::new("Connection", None), Live::new("Wi-Fi networks", Some("Secured networks ask for a password the first time")));
    refresh_status(st.clone()); refresh_nets(nets.clone(), false);
    let n2 = nets.clone(); let st2 = st.clone(); let again = action_row("Search again", Some("Scan for networks now"), "Rescan", move || { refresh_nets(n2.clone(), true); refresh_status(st2.clone()); });
    let tools = group("Tools", None, &[&w(&action_row("Advanced network settings", Some("VPN, static IP, hidden networks"), "Open", || { if which("nm-connection-editor") { spawn(&["nm-connection-editor"]); } else { toast("Install nm-connection-editor"); } }))]);
    page(&[group("Wi-Fi", None, &[&w(&sw), &w(&again)]), st.grp.clone(), nets.grp.clone(), tools])
}

// ---------- Bluetooth ----------
fn refresh_bt(devs: Rc<Live>) {
    devs.set(vec![busy("Loading devices…")]);
    bg(|| { let list = run(&["bluetoothctl", "devices"]); list.lines().filter_map(|l| { let mut p = l.splitn(3, ' '); p.next()?; let mac = p.next()?.to_string(); let name = p.next()?.to_string();
        let connected = run(&["bluetoothctl", "info", &mac]).contains("Connected: yes"); Some((mac, name, connected)) }).collect::<Vec<_>>() }, move |list| {
        if list.is_empty() { devs.set(vec![busy("No devices yet. Press Scan to look for some.")]); return; }
        let mut list = list; list.sort_by_key(|d| !d.2);
        let rows = list.into_iter().map(|(mac, name, on)| { let r = ar(&gtk::glib::markup_escape_text(&name), Some(&format!("{mac}{}", if on { " · Connected" } else { "" }))); r.add_prefix(&gtk::Image::from_icon_name("bluetooth-symbolic"));
            let b = gtk::Button::builder().label(if on { "Disconnect" } else { "Connect" }).valign(gtk::Align::Center).build(); if !on { b.add_css_class("suggested-action"); }
            let rm = gtk::Button::builder().icon_name("user-trash-symbolic").valign(gtk::Align::Center).tooltip_text("Forget this device").build(); rm.add_css_class("flat");
            { let (d, mac) = (devs.clone(), mac.clone()); b.connect_clicked(move |_| { toast(if on { "Disconnecting…" } else { "Connecting…" }); let (d, m) = (d.clone(), mac.clone()); bg(move || run_ok(&["bluetoothctl", if on { "disconnect" } else { "connect" }, &m]), move |ok| { if !ok { toast("Could not reach the device"); } refresh_bt(d); }); }); }
            { let (d, mac) = (devs.clone(), mac.clone()); rm.connect_clicked(move |_| { let (d, m) = (d.clone(), mac.clone()); bg(move || run_ok(&["bluetoothctl", "remove", &m]), move |_| refresh_bt(d)); }); }
            r.add_suffix(&rm); r.add_suffix(&b); w(&r) }).collect(); devs.set(rows); });
}
pub fn bluetooth_page() -> gtk::Widget {
    let sw = switch_row("Bluetooth", Some("Turn the adapter on or off"), run(&["bluetoothctl", "show"]).contains("Powered: yes"), |on| { run(&["bluetoothctl", "power", if on { "on" } else { "off" }]); });
    let devs = Live::new("Devices", Some("Paired and nearby devices")); refresh_bt(devs.clone());
    let d2 = devs.clone(); let scan = action_row("Scan for devices", Some("Put your device in pairing mode first"), "Scan", move || { toast("Scanning for 8 seconds…"); let d = d2.clone(); bg(|| run(&["bluetoothctl", "--timeout", "8", "scan", "on"]), move |_| refresh_bt(d)); });
    let tools = group("Tools", None, &[&w(&action_row("Bluetooth manager", Some("Pair with a PIN, send files"), "Open", || { if which("blueman-manager") { spawn(&["blueman-manager"]); } else { toast("Install blueman"); } }))]);
    page(&[group("Bluetooth", None, &[&w(&sw), &w(&scan)]), devs.grp.clone(), tools])
}

// ---------- Notifications (rsnotify reads these keys from wbpanel/config.json) ----------
/// On-screen display (volume, brightness, keyboard backlight): look, place, time and what it shows. rsnotify rereads settings.json on every show.
fn osd_groups() -> Vec<adw::PreferencesGroup> {
    let j = json_file(&app_file()); let st = ["macos", "tahoe", "material", "card", "minimal"]; let cur = j["osd_style"].as_str().unwrap_or("macos").to_string();
    let pick = crate::previews::style_picker("Look", &["macOS pill", "macOS square", "Material pill", "Material card", "Minimal"], st.iter().position(|x| *x == cur).unwrap_or(0), crate::previews::osd_look, move |i| { json_set(&app_file(), "osd_style", serde_json::json!(st[i])); toast("Saved"); spawn(&["rsnotify", "osd", "volume", "60"]); });
    let ps = ["auto", "bottom", "top", "left", "right", "center"]; let pc = j["osd_pos"].as_str().unwrap_or("auto");
    let pos = combo_row("Position", Some("Auto picks the usual place of each look"), &["Auto", "Bottom", "Top", "Left", "Right", "Center"], ps.iter().position(|x| *x == pc).unwrap_or(0) as u32, move |i| { json_set(&app_file(), "osd_pos", serde_json::json!(ps[i as usize])); toast("Saved"); spawn(&["rsnotify", "osd", "volume", "60"]); });
    let tm = spin_row("Stays for", Some("Seconds"), 0.5, 5.0, 0.5, 1, j["osd_time"].as_f64().unwrap_or(1.5), |v| { json_set(&app_file(), "osd_time", serde_json::json!(v)); toast("Saved"); });
    let sw = |t: &'static str, k: &'static str| w(&switch_row(t, None, j[k].as_bool().unwrap_or(true), move |v| { json_set(&app_file(), k, serde_json::json!(v)); toast("Saved"); }));
    vec![group("On-screen display", Some("The popup that appears when you change volume, brightness or the keyboard backlight"), &[&pick, &w(&pos), &w(&tm), &w(&action_row("Preview", None, "Show", || spawn(&["rsnotify", "osd", "brightness", "70"])))]),
        group("Show it for", None, &[&sw("Volume", "osd_volume"), &sw("Brightness", "osd_brightness"), &sw("Keyboard backlight", "osd_kbd")])]
}

/// Control center: which tiles and sliders show, how wide each is, panel width and density (rsnotify reads "cc" from settings.json on every open)
fn cc_groups() -> Vec<adw::PreferencesGroup> {
    let f = app_file(); let cc = json_file(&f)["cc"].clone();
    const ALL: &[(&str, &str)] = &[("wifi", "Wi-Fi"), ("bluetooth", "Bluetooth"), ("dnd", "Do not disturb"), ("airplane", "Airplane mode"), ("night", "Night light"), ("dark", "Dark mode"), ("caffeine", "Keep awake"), ("profile", "Performance mode"),
        ("screenshot", "Screenshot"), ("colorpicker", "Colour picker"), ("lock", "Lock"), ("settings", "Settings"), ("power", "Power"), ("volume", "Volume slider"), ("brightness", "Brightness slider"), ("mic", "Microphone slider"), ("media", "Now playing")];
    const SZ: [&str; 5] = ["xs", "s", "m", "l", "xl"];
    fn items() -> Vec<(String, String)> { json_file(&app_file())["cc"]["items"].as_array().map(|a| a.iter().filter_map(|x| Some((x["id"].as_str()?.to_string(), x["size"].as_str().map(String::from).unwrap_or_else(|| match x["span"].as_i64() { Some(2) => "m", Some(3) => "l", Some(n) if n >= 4 => "xl", _ => "s" }.into())))).collect())
        .unwrap_or_else(|| ["wifi", "bluetooth", "dnd", "volume", "brightness"].iter().map(|s| (s.to_string(), "s".to_string())).collect()) }
    let cur = items();
    let save = |id: &'static str, on: Option<bool>, size: Option<&'static str>| {
        let mut l = items(); if let Some(false) = on { l.retain(|x| x.0 != id); } else if !l.iter().any(|x| x.0 == id) { l.push((id.to_string(), size.unwrap_or("s").to_string())); }
        if let Some(sz) = size { if let Some(x) = l.iter_mut().find(|x| x.0 == id) { x.1 = sz.to_string(); } }
        let mut c = json_file(&app_file())["cc"].clone(); if !c.is_object() { c = serde_json::json!({}); }
        c["items"] = serde_json::json!(l.iter().map(|x| serde_json::json!({"id": x.0, "size": x.1})).collect::<Vec<_>>()); json_set(&app_file(), "cc", c); toast("Saved"); };
    let mut rows: Vec<gtk::Widget> = vec![];
    for (id, name) in ALL.iter().copied() {
        let c = cur.iter().find(|x| x.0 == id); let row = adw::ExpanderRow::builder().title(name).show_enable_switch(true).enable_expansion(c.is_some()).build();
        let sp = combo_row("Size", Some("XS compact, S one column, M two, L three, XL the full row"), &["XS", "S", "M", "L", "XL"], c.and_then(|x| SZ.iter().position(|s| *s == x.1)).unwrap_or(1) as u32, move |i| save(id, None, Some(SZ[i as usize])));
        row.add_row(&sp); row.connect_enable_expansion_notify(move |r| save(id, Some(r.enables_expansion()), None)); rows.push(w(&row));
    }
    let set = move |k: &'static str, v: serde_json::Value| { let mut c = json_file(&app_file())["cc"].clone(); if !c.is_object() { c = serde_json::json!({}); } c[k] = v; json_set(&app_file(), "cc", c); toast("Saved"); };
    let dn = ["compact", "regular", "large"]; let dcur = cc["density"].as_str().unwrap_or("regular");
    let dens = crate::previews::style_picker("Tile size", &["Compact", "Regular", "Large"], dn.iter().position(|x| *x == dcur).unwrap_or(1), crate::previews::cc_density, move |i| set("density", serde_json::json!(dn[i])));
    let wid = spin_row("Panel width", Some("In pixels"), 300.0, 640.0, 10.0, 0, cc["width"].as_f64().unwrap_or(380.0), move |v| set("width", serde_json::json!(v as i64)));
    let cols = spin_row("Columns", Some("0 = automatic: more columns as the panel gets wider"), 0.0, 6.0, 1.0, 0, cc["cols"].as_f64().unwrap_or(0.0), move |v| set("cols", serde_json::json!(v as i64)));
    let st = switch_row("System stats", Some("Battery, CPU and memory line"), cc["stats"].as_bool().unwrap_or(true), move |v| set("stats", serde_json::json!(v)));
    let nt = switch_row("Notification list", None, cc["notifications"].as_bool().unwrap_or(true), move |v| set("notifications", serde_json::json!(v)));
    let rr: Vec<&gtk::Widget> = rows.iter().collect();
    vec![group("Control center size", Some("Applies the next time the panel opens"), &[&w(&wid), &w(&cols), &dens, &w(&st), &w(&nt)]), group("Control center widgets", Some("Switch a widget on or off and pick its size. You can also right-click a widget in the panel itself to resize, move or remove it"), &rr)]
}

pub fn notify_page() -> gtk::Widget {
    let f = format!("{}/.config/wbpanel/config.json", home()); let j = json_file(&f);
    let pos = ["top-right", "top-center", "top-left", "bottom-right", "bottom-center", "bottom-left"]; let cur = j["notif_pos"].as_str().unwrap_or("top-right");
    let (f1, f2, f3) = (f.clone(), f.clone(), f.clone());
    let place = crate::previews::style_picker("Position", &["Top right", "Top center", "Top left", "Bottom right", "Bottom center", "Bottom left"], pos.iter().position(|p| *p == cur).unwrap_or(0), crate::previews::notify_pos, move |i| { json_set(&f1, "notif_pos", serde_json::json!(pos[i])); toast("Saved"); spawn(&["notify-send", "-a", "Niriel", "Position changed", "Notifications will appear here"]); });
    let secs = spin_row("Show for", Some("Seconds before a popup goes away (urgent ones stay)"), 2.0, 30.0, 1.0, 0, j["notif_timeout"].as_f64().unwrap_or(6.0), move |v| { json_set(&f2, "notif_timeout", serde_json::json!(v)); toast("Saved"); });
    let op = scale_row("Opacity", Some("100 = solid, lower = more see-through"), 20.0, 100.0, 5.0, (j["notif_opacity"].as_f64().unwrap_or(0.9) * 100.0).round(), move |v| { json_set(&f3, "notif_opacity", serde_json::json!(v / 100.0)); toast("Saved"); });
    let sty = ["classic", "macos", "material", "compact", "bar"]; let fs = f.clone();
    let look = crate::previews::style_picker("Look", &["Classic", "macOS", "Material", "Compact", "Side bar"], sty.iter().position(|x| Some(*x) == j["notif_style"].as_str()).unwrap_or(0), crate::previews::notify_look, move |i| { json_set(&fs, "notif_style", serde_json::json!(sty[i])); toast("Saved"); spawn(&["notify-send", "-a", "Niriel", "Hello", "This is how a notification looks"]); });
    let mut gs = vec![group("Look", Some("Each popup shows the app's icon. Screenshots and recordings show their picture"), &[&look]), group("Position", Some("Where notification popups appear"), &[&place]), group("Popups", None, &[&w(&secs), &w(&op), &w(&action_row("Send a test", None, "Send", || spawn(&["notify-send", "-a", "Niriel", "Hello", "This is how a notification looks"])))]),
        group("Control center", Some("Opens from the bell in the top bar, or with Super+N"), &[&w(&action_row("Open control center", None, "Open", || spawn(&["rsnotify", "toggle"])))])];
    gs.extend(osd_groups()); gs.extend(cc_groups()); page(&gs)
}
