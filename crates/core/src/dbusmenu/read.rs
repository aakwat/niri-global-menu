use zbus::Connection;

use super::{
  layout::children_of,
  proxy::{DBusMenuProxy, connect},
};
use crate::{
  Result,
  appmenu::MenuRef,
  menu::{ItemAction, MenuEntry, MenuItem},
};

const ROOT: i32 = 0;
const ONE_LEVEL: i32 = 1;
const ALL_LEVELS: i32 = -1;

pub(crate) fn prime_menu(connection: &Connection, menu: &MenuRef) -> Result<()> {
  Ok(zbus::block_on(prime(connection, menu))?)
}

pub(crate) fn read_menu(connection: &Connection, menu: &MenuRef) -> Result<Vec<MenuItem>> {
  Ok(zbus::block_on(read(connection, menu))?)
}

// Qt fills a submenu only once it has been told the submenu is about to show.
async fn prime(connection: &Connection, menu: &MenuRef) -> zbus::Result<()> {
  let proxy = connect(connection, menu).await?;
  for item in layout(&proxy, ONE_LEVEL).await? {
    if let MenuItem::Entry(MenuEntry {
      action: Some(ItemAction::DBusMenu { id }),
      ..
    }) = item
    {
      let _ = proxy.about_to_show(id).await;
    }
  }
  Ok(())
}

async fn read(connection: &Connection, menu: &MenuRef) -> zbus::Result<Vec<MenuItem>> {
  layout(&connect(connection, menu).await?, ALL_LEVELS).await
}

async fn layout(proxy: &DBusMenuProxy<'_>, depth: i32) -> zbus::Result<Vec<MenuItem>> {
  let (_revision, root) = proxy.get_layout(ROOT, depth, &[]).await?;
  Ok(children_of(root))
}
