use zbus::{Connection, OwnedObjectPath, Proxy, fdo, names::UniqueName};

use super::{MenuRef, object_tree::exported_objects, pid_cache::PidCache};

const DBUSMENU: &str = "com.canonical.dbusmenu";
const TRAY_ITEM: &str = "org.kde.StatusNotifierItem";
const TRAY_ITEM_MENU: &str = "Menu";

/// Returns the process's window menubars, oldest first.
pub(super) async fn find_menubars(
  connection: &Connection,
  pids: &mut PidCache,
  pid: u32,
) -> zbus::Result<Vec<MenuRef>> {
  let bus = fdo::DBusProxy::new(connection).await?;
  let mut menubars = Vec::new();
  for service in pids.services_of(&bus, pid).await? {
    menubars.extend(menubars_of(connection, &service).await);
  }
  menubars.sort_by_cached_key(creation_order);
  Ok(menubars)
}

// A menu that no tray icon claims as its own is taken to be a window's menubar.
async fn menubars_of(connection: &Connection, service: &UniqueName<'_>) -> Vec<MenuRef> {
  let objects = exported_objects(connection, service).await;
  let mut tray_menus = Vec::new();
  for item in objects.iter().filter(|object| object.implements(TRAY_ITEM)) {
    tray_menus.extend(tray_menu_of(connection, service, &item.path).await);
  }
  objects
    .iter()
    .filter(|object| object.implements(DBUSMENU))
    .filter_map(|object| OwnedObjectPath::try_from(object.path.as_str()).ok())
    .filter(|path| !tray_menus.contains(path))
    .map(|path| MenuRef {
      service: service.to_owned().into(),
      path,
    })
    .collect()
}

async fn tray_menu_of(connection: &Connection, service: &UniqueName<'_>, item: &str) -> Option<OwnedObjectPath> {
  let proxy = Proxy::new(connection, service.to_owned(), item.to_owned(), TRAY_ITEM)
    .await
    .ok()?;
  proxy.get_property(TRAY_ITEM_MENU).await.ok()
}

fn creation_order(menu: &MenuRef) -> (String, u64) {
  let (parent, name) = menu.path.rsplit_once('/').unwrap_or_default();
  (parent.to_owned(), name.parse().unwrap_or_default())
}
