use zbus::Connection;

use super::{MenuItem, layout::children_of, proxy::DBusMenuProxy};
use crate::{Result, appmenu::MenuRef};

const ROOT: i32 = 0;
const ONE_LEVEL: i32 = 1;
const ALL_LEVELS: i32 = -1;

pub fn read_menu(connection: &Connection, menu: &MenuRef) -> Result<Vec<MenuItem>> {
  Ok(zbus::block_on(read(connection, menu))?)
}

async fn read(connection: &Connection, menu: &MenuRef) -> zbus::Result<Vec<MenuItem>> {
  let proxy = DBusMenuProxy::builder(connection)
    .destination(menu.service.clone())
    .path(menu.path.clone())
    .build()
    .await?;

  // Qt fills a submenu only once it has been told the submenu is about to show.
  for item in layout(&proxy, ONE_LEVEL).await? {
    if let MenuItem::Entry(entry) = item {
      let _ = proxy.about_to_show(entry.id).await;
    }
  }
  layout(&proxy, ALL_LEVELS).await
}

async fn layout(proxy: &DBusMenuProxy<'_>, depth: i32) -> zbus::Result<Vec<MenuItem>> {
  let (_revision, root) = proxy.get_layout(ROOT, depth, &[]).await?;
  Ok(children_of(root))
}
