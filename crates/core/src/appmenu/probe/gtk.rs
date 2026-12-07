use zbus::{Connection, OwnedObjectPath, names::OwnedUniqueName};

use crate::{
  appmenu::{MenuRef, Protocol, object_tree::ExportedObject},
  gtkmenu,
};

const MENUS: &str = "org.gtk.Menus";
const ACTIONS: &str = "org.gtk.Actions";

pub(super) async fn menubars(
  connection: &Connection,
  service: &OwnedUniqueName,
  objects: &[ExportedObject],
) -> Vec<MenuRef> {
  let mut menubars = Vec::new();
  for menu in objects.iter().filter(|object| object.implements(MENUS)) {
    let Some(candidate) = menu_ref(service, menu, objects) else {
      continue;
    };
    // A window that shows no menubar, such as a start screen, still exports an empty one.
    if gtkmenu::has_items(connection, &candidate).await {
      menubars.push(candidate);
    }
  }
  menubars
}

fn menu_ref(service: &OwnedUniqueName, menu: &ExportedObject, objects: &[ExportedObject]) -> Option<MenuRef> {
  let actions = objects
    .iter()
    .filter(|object| object.implements(ACTIONS) && is_ancestor(&object.path, &menu.path))
    .max_by_key(|object| object.path.len())?;
  Some(MenuRef {
    service: service.clone(),
    path: OwnedObjectPath::try_from(menu.path.as_str()).ok()?,
    protocol: Protocol::GtkMenus {
      actions: OwnedObjectPath::try_from(actions.path.as_str()).ok()?,
    },
  })
}

fn is_ancestor(ancestor: &str, path: &str) -> bool {
  path.strip_prefix(ancestor).is_some_and(|rest| rest.starts_with('/'))
}
