mod dbusmenu;
mod gtk;

use zbus::{Connection, fdo};

use super::{MenuRef, object_tree::exported_objects, pid_cache::PidCache};

/// Returns the process's window menubars, oldest first.
pub(super) async fn find_menubars(
  connection: &Connection,
  pids: &mut PidCache,
  pid: u32,
) -> zbus::Result<Vec<MenuRef>> {
  let bus = fdo::DBusProxy::new(connection).await?;
  let mut menubars = Vec::new();
  for service in pids.services_of(&bus, pid).await? {
    let objects = exported_objects(connection, &service).await;
    menubars.extend(dbusmenu::menubars(connection, &service, &objects).await);
    menubars.extend(gtk::menubars(connection, &service, &objects).await);
  }
  menubars.sort_by_cached_key(creation_order);
  Ok(menubars)
}

fn creation_order(menu: &MenuRef) -> (String, u64) {
  let (parent, name) = menu.path.rsplit_once('/').unwrap_or_default();
  (parent.to_owned(), name.parse().unwrap_or_default())
}
