//! Icon style shared by rsbar and rsnotify: Nerd Font glyphs (default) or Material Symbols ligatures.
//! The choice is `bar_icons` ("nerd" | "material") in ~/.config/nirisettings/settings.json.
use std::sync::OnceLock;

fn mode() -> &'static str {
    static M: OnceLock<String> = OnceLock::new();
    M.get_or_init(|| {
        let p = format!("{}/.config/nirisettings/settings.json", std::env::var("HOME").unwrap_or_default());
        serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(p).unwrap_or_default()).ok().and_then(|v| v["bar_icons"].as_str().map(String::from)).unwrap_or_default()
    })
}
pub fn material() -> bool { mode().starts_with("material") }
/// Pango attributes of the chosen Material Symbols look: material (rounded), -outlined, -sharp, -filled, -bold
fn face() -> &'static str {
    match mode() { "material-outlined" => "font_family=\"Material Symbols Outlined\"", "material-sharp" => "font_family=\"Material Symbols Sharp\"",
        "material-filled" => "font_desc=\"Material Symbols Rounded @FILL=1\"", "material-bold" => "font_desc=\"Material Symbols Rounded @wght=700\"",
        _ => "font_family=\"Material Symbols Rounded\"" }
}
pub fn themed() -> bool { mode() == "theme" }
/// freedesktop symbolic icon for a glyph, drawn from the icon theme in use
fn theme_name(c: char) -> Option<&'static str> {
    let u = c as u32;
    if let Some(i) = DIS.iter().position(|x| *x == u) { return Some(["battery-empty-symbolic", "battery-caution-symbolic", "battery-caution-symbolic", "battery-low-symbolic", "battery-low-symbolic", "battery-good-symbolic", "battery-good-symbolic", "battery-good-symbolic", "battery-full-symbolic", "battery-full-symbolic", "battery-full-symbolic"][i]); }
    if let Some(i) = CHG.iter().position(|x| *x == u) { return Some(["battery-empty-charging-symbolic", "battery-caution-charging-symbolic", "battery-caution-charging-symbolic", "battery-low-charging-symbolic", "battery-low-charging-symbolic", "battery-good-charging-symbolic", "battery-good-charging-symbolic", "battery-good-charging-symbolic", "battery-full-charging-symbolic", "battery-full-charging-symbolic", "battery-full-charged-symbolic"][i]); }
    Some(match u {
        0xF05A9 => "network-wireless-signal-excellent-symbolic", 0xF05AA => "network-wireless-offline-symbolic", 0xF0200 => "network-wired-symbolic", 0xF00AF => "bluetooth-active-symbolic", 0xF00B1 => "bluetooth-active-symbolic", 0xF00B2 => "bluetooth-disabled-symbolic",
        0xF057E => "audio-volume-high-symbolic", 0xF0580 => "audio-volume-low-symbolic", 0xF057F => "audio-volume-muted-symbolic", 0xF075F => "audio-volume-muted-symbolic", 0xF00E0 => "display-brightness-symbolic",
        0xF009A => "preferences-system-notifications-symbolic", 0xF0425 => "system-shutdown-symbolic", 0xF0EE0 => "utilities-system-monitor-symbolic", 0xF035B => "drive-harddisk-symbolic", 0xF050F => "temperature-symbolic",
        0xF0493 => "emblem-system-symbolic", 0xF0156 => "window-close-symbolic", 0xF303 => "start-here-symbolic", 0xF0379 => "video-display-symbolic", 0xF02CA => "drive-harddisk-symbolic", 0xF0594 => "weather-clear-night-symbolic", 0xF05A8 => "weather-clear-symbolic", 0xF0100 => "camera-photo-symbolic", 0xF020A => "color-select-symbolic", 0xF075A => "audio-x-generic-symbolic", 0xF04E1 => "network-transmit-receive-symbolic", _ => return None })
}
/// In theme mode: the leading glyph as an icon name, and the rest of the text.
pub fn split(s: &str) -> (Option<&'static str>, &str) {
    let mut it = s.chars(); match it.next().and_then(theme_name) { Some(n) if themed() => (Some(n), it.as_str().trim_start()), _ => (None, s) }
}
const DIS: [u32; 11] = [0xF008E, 0xF007A, 0xF007B, 0xF007C, 0xF007D, 0xF007E, 0xF007F, 0xF0080, 0xF0081, 0xF0082, 0xF0079];
const CHG: [u32; 11] = [0xF089F, 0xF089C, 0xF0086, 0xF0087, 0xF0088, 0xF089D, 0xF0089, 0xF089E, 0xF008A, 0xF008B, 0xF0085];
const DIS_N: [&str; 11] = ["battery_0_bar", "battery_1_bar", "battery_1_bar", "battery_2_bar", "battery_3_bar", "battery_3_bar", "battery_4_bar", "battery_5_bar", "battery_5_bar", "battery_6_bar", "battery_full"];
const CHG_N: [&str; 11] = ["battery_charging_20", "battery_charging_20", "battery_charging_30", "battery_charging_30", "battery_charging_50", "battery_charging_50", "battery_charging_60", "battery_charging_60", "battery_charging_80", "battery_charging_90", "battery_charging_full"];

fn name(c: char) -> Option<&'static str> {
    let u = c as u32;
    if let Some(i) = DIS.iter().position(|x| *x == u) { return Some(DIS_N[i]); }
    if let Some(i) = CHG.iter().position(|x| *x == u) { return Some(CHG_N[i]); }
    Some(match u {
        0xF05A9 => "wifi", 0xF05AA => "wifi_off", 0xF0200 => "lan", 0xF00AF => "bluetooth", 0xF00B1 => "bluetooth_connected", 0xF00B2 => "bluetooth_disabled",
        0xF057E => "volume_up", 0xF0580 => "volume_down", 0xF057F => "volume_mute", 0xF075F => "volume_off", 0xF00E0 => "brightness_medium",
        0xF009A => "notifications", 0xF009B => "notifications_off", 0xF0425 => "power_settings_new", 0xF0EE0 => "speed", 0xF035B => "memory", 0xF050F => "thermostat",
        0xF0176 => "local_cafe", 0xF0FC6 => "bedtime", 0xF0493 => "settings", 0xF0156 => "close", 0xF303 => "apps", 0xF0379 => "desktop_windows", 0xF02CA => "hard_drive", 0xF0594 => "dark_mode", 0xF05A8 => "light_mode", 0xF0100 => "photo_camera", 0xF020A => "colorize", 0xF075A => "music_note", 0xF04E1 => "swap_vert", 0xF030C => "keyboard", _ => return None })
}
/// Pango markup for `s`: plain (escaped) text, with icon glyphs swapped for Material Symbols when that style is chosen.
pub fn markup(s: &str) -> String {
    let m = material(); let mut out = String::new();
    for c in s.chars() {
        match (m, if m { name(c) } else { None }) {
            (true, Some(n)) => out.push_str(&format!("<span {} size=\"large\">{n}</span>", face())),
            _ => match c { '&' => out.push_str("&amp;"), '<' => out.push_str("&lt;"), '>' => out.push_str("&gt;"), _ => out.push(c) },
        }
    }
    out
}

/// Per-widget icon chosen in settings (`bar_icon` map in settings.json): a Material Symbols name
pub fn override_for(id: &str) -> Option<String> {
    static M: OnceLock<serde_json::Value> = OnceLock::new();
    let m = M.get_or_init(|| {
        let p = format!("{}/.config/nirisettings/settings.json", std::env::var("HOME").unwrap_or_default());
        serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(p).unwrap_or_default()).map(|v| v["bar_icon"].clone()).unwrap_or_default()
    });
    m[id].as_str().filter(|s| !s.is_empty()).map(String::from)
}
/// `s` with its leading icon glyph (if any) replaced by the chosen Material icon
pub fn with_override(name: &str, s: &str) -> String {
    let mut it = s.chars(); let first = it.clone().next().map(|c| (c as u32 >= 0xE000 && (c as u32) <= 0xF8FF) || c as u32 >= 0xF0000).unwrap_or(false);
    let rest = if first { it.next(); it.as_str().to_string() } else { s.to_string() };
    if let Some(cp) = name.strip_prefix("nf:").and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) { let esc = rest.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"); return format!("{cp}{esc}"); }
    let esc = rest.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!("<span {} size=\"large\">{}</span>{}", face(), name.replace(|c: char| !(c.is_ascii_alphanumeric() || c == '_'), ""), esc)
}
