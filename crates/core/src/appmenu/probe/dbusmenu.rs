use zbus::{Connection, OwnedObjectPath, Proxy, names::OwnedUniqueName};

use crate::appmenu::{MenuRef, Protocol, object_tree::ExportedObject};

const DBUSMENU: &str = "com.canonical.dbusmenu";
const TRAY_ITEM: &str = "org.kde.StatusNotifierItem";
const TRAY_ITEM_MENU: &str = "Menu";

// A menu that no tray icon claims as its own is taken to be a window's menubar.
pub(super) async fn menubars(
  connection: &Connection,
  service: &OwnedUniqueName,
  objects: &[ExportedObject],
) -> Vec<MenuRef> {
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
      service: service.clone(),
      path,
      protocol: Protocol::DBusMenu,
    })
    .collect()
}

async fn tray_menu_of(connection: &Connection, service: &OwnedUniqueName, item: &str) -> Option<OwnedObjectPath> {
  let proxy = Proxy::new(connection, service.clone(), item.to_owned(), TRAY_ITEM)
    .await
    .ok()?;
  proxy.get_property(TRAY_ITEM_MENU).await.ok()
}
