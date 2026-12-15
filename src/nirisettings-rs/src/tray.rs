// StatusNotifierItem tray (watcher + host) for rsbar. D-Bus runs on its own thread; the GTK side polls a channel.
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use zbus::{blocking::{connection::Builder, Connection, Proxy}, interface, message::Header};

pub struct Item { pub key: String, pub id: String, pub title: String, pub icon: String, pub theme_path: String, pub pixmap: Option<(i32, i32, Vec<u8>)> }
pub enum Ev { Add(Item), Remove(String) }
pub enum Cmd { Click(String, u32, i32, i32) }

struct Watcher { items: Arc<Mutex<Vec<String>>>, tx: mpsc::Sender<String> }
#[interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    fn register_status_notifier_item(&self, service: String, #[zbus(header)] hdr: Header<'_>) {
        let sender = hdr.sender().map(|s| s.to_string()).unwrap_or_default();
        let key = if service.starts_with('/') { format!("{sender}{service}") } else { service };
        let mut v = self.items.lock().unwrap(); if !v.contains(&key) { v.push(key.clone()); let _ = self.tx.send(key); }
    }
    fn register_status_notifier_host(&self, _service: String) {}
    #[zbus(property)] fn registered_status_notifier_items(&self) -> Vec<String> { self.items.lock().unwrap().clone() }
    #[zbus(property)] fn is_status_notifier_host_registered(&self) -> bool { true }
    #[zbus(property)] fn protocol_version(&self) -> i32 { 0 }
}

fn split(key: &str) -> (String, String) { match key.find('/') { Some(i) => (key[..i].to_string(), key[i..].to_string()), None => (key.to_string(), "/StatusNotifierItem".into()) } }
fn read_item(conn: &Connection, key: &str, ignore: &[String]) -> Option<Item> {
    let (bus, path) = split(key); let p = Proxy::new(conn, bus, path, "org.kde.StatusNotifierItem").ok()?;
    let title = p.get_property::<String>("Title").unwrap_or_default(); let id = p.get_property::<String>("Id").unwrap_or_default();
    if ignore.iter().any(|i| *i == title || *i == id) { return None; }
    Some(Item { key: key.into(), id, title, icon: p.get_property::<String>("IconName").unwrap_or_default(), theme_path: p.get_property::<String>("IconThemePath").unwrap_or_default(),
        pixmap: p.get_property::<Vec<(i32, i32, Vec<u8>)>>("IconPixmap").ok().and_then(|v| v.into_iter().max_by_key(|p| p.0)) })
}

pub fn start(ignore: Vec<String>) -> Option<(mpsc::Receiver<Ev>, mpsc::Sender<Cmd>)> {
    let (ev_tx, ev_rx) = mpsc::channel(); let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>(); let (reg_tx, reg_rx) = mpsc::channel::<String>();
    let items = Arc::new(Mutex::new(vec![]));
    let conn = Builder::session().ok()?.name("org.kde.StatusNotifierWatcher").ok()?.serve_at("/StatusNotifierWatcher", Watcher { items: items.clone(), tx: reg_tx }).ok()?.build().ok()?;
    std::thread::spawn(move || { let mut live: Vec<String> = vec![]; let dbus = zbus::blocking::fdo::DBusProxy::new(&conn).ok();
        loop {
            while let Ok(key) = reg_rx.try_recv() { if let Some(it) = read_item(&conn, &key, &ignore) { live.push(key); let _ = ev_tx.send(Ev::Add(it)); } }
            while let Ok(Cmd::Click(key, button, x, y)) = cmd_rx.try_recv() { let (bus, path) = split(&key);
                if let Ok(p) = Proxy::new(&conn, bus, path, "org.kde.StatusNotifierItem") { let m = match button { 1 => "Activate", 2 => "SecondaryActivate", _ => "ContextMenu" }; let _ = p.call_method(m, &(x, y)); } }
            if let Some(d) = &dbus { live.retain(|k| { let (bus, _) = split(k); let alive = zbus::names::BusName::try_from(bus.as_str()).ok().map(|b| d.name_has_owner(b).unwrap_or(true)).unwrap_or(true); if !alive { items.lock().unwrap().retain(|x| x != k); let _ = ev_tx.send(Ev::Remove(k.clone())); } alive }); }
            std::thread::sleep(Duration::from_millis(250));
        } });
    Some((ev_rx, cmd_tx))
}
