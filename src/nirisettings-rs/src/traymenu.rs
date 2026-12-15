//! com.canonical.dbusmenu client: fetches an app's tray menu so rsbar can draw it itself.
use std::collections::HashMap;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

pub struct Entry { pub id: i32, pub label: String, pub enabled: bool, pub sep: bool, pub check: Option<bool>, pub icon: String, pub kids: Vec<Entry> }

fn un<'a>(v: &'a Value<'a>) -> &'a Value<'a> { match v { Value::Value(b) => un(b), o => o } }
fn build(id: i32, get: &dyn Fn(&str) -> Option<String>, kids: Vec<Entry>) -> Option<Entry> {
    if get("visible").as_deref() == Some("false") { return None; }
    let label = get("label").unwrap_or_default().replace("__", "\u{1}").replace('_', "").replace('\u{1}', "_");
    let check = match get("toggle-type").as_deref() { Some("checkmark") | Some("radio") => Some(get("toggle-state").as_deref() == Some("1")), _ => None };
    Some(Entry { id, label, enabled: get("enabled").as_deref() != Some("false"), sep: get("type").as_deref() == Some("separator"), check, icon: get("icon-name").unwrap_or_default(), kids })
}
fn text(v: &Value) -> Option<String> { match un(v) { Value::Str(s) => Some(s.to_string()), Value::Bool(b) => Some(b.to_string()), Value::I32(i) => Some(i.to_string()), _ => None } }
fn parse(v: &Value) -> Option<Entry> {
    let Value::Structure(s) = un(v) else { return None }; let f = s.fields(); if f.len() < 3 { return None; }
    let id = match un(&f[0]) { Value::I32(i) => *i, _ => return None };
    let mut props: HashMap<String, String> = HashMap::new();
    if let Value::Dict(d) = un(&f[1]) { for (k, val) in d.iter() { if let (Some(k), Some(val)) = (text(k), text(val)) { props.insert(k, val); } } }
    let kids = if let Value::Array(a) = un(&f[2]) { a.iter().filter_map(parse).collect() } else { vec![] };
    build(id, &|k| props.get(k).cloned(), kids)
}
fn split(key: &str) -> (String, String) { match key.find('/') { Some(i) => (key[..i].to_string(), key[i..].to_string()), None => (key.to_string(), "/StatusNotifierItem".into()) } }

/// Top-level entries of the item's menu, or None when it has no dbusmenu (then fall back to the app's own ContextMenu).
pub fn fetch(key: &str) -> Option<Vec<Entry>> {
    let conn = Connection::session().ok()?; let (bus, path) = split(key);
    let item = Proxy::new(&conn, bus.clone(), path, "org.kde.StatusNotifierItem").ok()?;
    let menu: OwnedObjectPath = item.get_property("Menu").ok()?;
    let m = Proxy::new(&conn, bus, menu, "com.canonical.dbusmenu").ok()?;
    let _ = m.call_method("AboutToShow", &(0i32,));
    let msg = m.call_method("GetLayout", &(0i32, -1i32, Vec::<&str>::new())).ok()?;
    let (_, (_, _, kids)): (u32, (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>)) = msg.body().deserialize().ok()?;
    Some(kids.iter().filter_map(|k| parse(k)).collect())
}
pub fn click(key: &str, id: i32) {
    let Ok(conn) = Connection::session() else { return }; let (bus, path) = split(key);
    let Ok(item) = Proxy::new(&conn, bus.clone(), path, "org.kde.StatusNotifierItem") else { return };
    let Ok(menu) = item.get_property::<OwnedObjectPath>("Menu") else { return };
    if let Ok(m) = Proxy::new(&conn, bus, menu, "com.canonical.dbusmenu") { let _ = m.call_method("Event", &(id, "clicked", Value::from(0i32), 0u32)); }
}
