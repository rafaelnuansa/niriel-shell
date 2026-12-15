//! Sound and Power pages.
use crate::util::*;
use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use serde_json::Value;

fn changed() { toast("Saved"); }
/// (name, description, is default) of every sink ("sinks") or source ("sources") without monitors.
fn devices(kind: &str) -> Vec<(String, String, bool)> {
    let def = run(&["pactl", if kind == "sinks" { "get-default-sink" } else { "get-default-source" }]);
    serde_json::from_str::<Value>(&run(&["pactl", "-f", "json", "list", kind])).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default().iter()
        .filter(|d| !d["name"].as_str().unwrap_or("").ends_with(".monitor")).map(|d| { let n = d["name"].as_str().unwrap_or("").to_string(); let on = n == def; (n, d["description"].as_str().unwrap_or("?").to_string(), on) }).collect()
}
fn io_group(title: &str, kind: &'static str) -> Option<adw::PreferencesGroup> {
    let devs = devices(kind); if devs.is_empty() { return None; }
    let (set, mute, vol_get, mute_get) = if kind == "sinks" { ("set-default-sink", "set-sink-mute", &["pamixer", "--get-volume"][..], &["pamixer", "--get-mute"][..]) } else { ("set-default-source", "set-source-mute", &["pamixer", "--default-source", "--get-volume"][..], &["pamixer", "--default-source", "--get-mute"][..]) };
    let labels: Vec<&str> = devs.iter().map(|d| d.1.as_str()).collect(); let names: Vec<String> = devs.iter().map(|d| d.0.clone()).collect();
    let pick = combo_row("Device", None, &labels, devs.iter().position(|d| d.2).unwrap_or(0) as u32, move |i| { run(&["pactl", set, &names[i as usize]]); changed(); });
    let v: f64 = run(vol_get).parse().unwrap_or(50.0);
    let vol = scale_row("Volume", None, 0.0, 100.0, 1.0, v, move |v| { let a = if kind == "sinks" { vec!["pamixer".to_string()] } else { vec!["pamixer".to_string(), "--default-source".into()] }; let mut a = a; a.extend(["--set-volume".into(), (v as i64).to_string()]); let r: Vec<&str> = a.iter().map(|s| s.as_str()).collect(); run(&r); });
    let sw = switch_row("Muted", None, run(mute_get) == "true", move |on| { run(&["pactl", mute, if kind == "sinks" { "@DEFAULT_SINK@" } else { "@DEFAULT_SOURCE@" }, if on { "1" } else { "0" }]); });
    Some(group(title, None, &[&w(&pick), &w(&vol), &w(&sw)]))
}
pub fn sound_page() -> gtk::Widget {
    let mut g: Vec<adw::PreferencesGroup> = vec![]; if let Some(o) = io_group("Output", "sinks") { g.push(o); } if let Some(i) = io_group("Input", "sources") { g.push(i); }
    if g.is_empty() { g.push(group("Sound", None, &[&w(&ar("No audio server found", Some("Start PipeWire or PulseAudio")))])); }
    g.push(group("Tools", None, &[&w(&action_row("Advanced mixer", Some("Per-app volume, cards, profiles"), "Open", || { if which("pavucontrol") { spawn(&["pavucontrol"]); } else { toast("Install pavucontrol"); } }))])); page(&g)
}

fn bat(f: &str) -> String { rd(&format!("/sys/class/power_supply/BAT0/{f}")).trim().to_string() }
pub fn power_page() -> gtk::Widget {
    let mut groups: Vec<adw::PreferencesGroup> = vec![];
    let list = run(&["powerprofilesctl", "list"]); let profs: Vec<String> = list.lines().filter_map(|l| l.trim().trim_start_matches('*').trim().strip_suffix(':').map(|s| s.to_string())).filter(|s| !s.contains(' ')).collect();
    if !profs.is_empty() {
        let cur = run(&["powerprofilesctl", "get"]); let nice: Vec<String> = profs.iter().map(|p| match p.as_str() { "power-saver" => "Power saver".into(), "balanced" => "Balanced".into(), "performance" => "Performance".into(), o => o.to_string() }).collect(); let l: Vec<&str> = nice.iter().map(|s| s.as_str()).collect();
        let p2 = profs.clone(); groups.push(group("Power mode", Some("Trade speed for battery life"), &[&w(&combo_row("Mode", None, &l, profs.iter().position(|p| *p == cur).unwrap_or(0) as u32, move |i| { run(&["powerprofilesctl", "set", &p2[i as usize]]); changed(); }))]));
    }
    if std::path::Path::new("/sys/class/power_supply/BAT0").exists() {
        let (cap, st) = (bat("capacity"), bat("status")); let full: f64 = bat("energy_full").parse().unwrap_or(0.0); let design: f64 = bat("energy_full_design").parse().unwrap_or(0.0);
        let health = if design > 0.0 { format!("{:.0}% of original capacity", full / design * 100.0) } else { "unknown".into() };
        let rate: f64 = bat("power_now").parse().unwrap_or(0.0) / 1e6; let lim = bat("charge_control_end_threshold");
        let mut rows = vec![w(&ar("Charge", Some(&format!("{cap}% · {st}")))), w(&ar("Battery health", Some(&health))), w(&ar("Power draw", Some(&format!("{rate:.1} W"))))];
        if !lim.is_empty() {
            let f = "/sys/class/power_supply/BAT0/charge_control_end_threshold";
            if std::fs::OpenOptions::new().write(true).open(f).is_ok() {
                // in the "defaults" capture (QUIET) the default is 100: no limit
                let cur = json_file(&app_file())["charge_limit"].as_f64().unwrap_or(if QUIET.with(|q| q.get()) { 100.0 } else { lim.parse().unwrap_or(100.0) });
                rows.push(w(&spin_row("Charge limit", Some("Stop charging at this level so the battery lasts longer. 80% suits everyday use, 100% = no limit"), 50.0, 100.0, 5.0, 0, cur,
                    move |v| { if std::fs::write(f, (v as i64).to_string()).is_ok() { json_set(&app_file(), "charge_limit", serde_json::json!(v as i64)); changed(); } else { toast("Could not change the charge limit"); } })));
            } else {
                rows.push(w(&action_row("Charge limit", Some(&format!("Now {lim}%. Allow Niriel to change it (asks for your password once)")), "Allow", move || {
                    spawn(&["pkexec", "sh", "-c", &format!("printf 'z {f} 0664 root wheel -\\n' > /etc/tmpfiles.d/niriel-battery.conf && systemd-tmpfiles --create /etc/tmpfiles.d/niriel-battery.conf")]); toast("Reopen this page after approving"); })));
            }
        }
        groups.push(group("Battery", None, &rows.iter().collect::<Vec<_>>()));
    }
    groups.push(group("When to sleep", None, &[&w(&action_row("Lock, screen off and suspend times", Some("Set in Lock & screensaver"), "Open", || spawn(&["nirisettings", "lock"])))]));
    page(&groups)
}
