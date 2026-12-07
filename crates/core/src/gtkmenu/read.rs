use zbus::{Connection, OwnedObjectPath};

use super::{
  fetch::{ROOT, fetch_menus, root_has_items},
  proxy::{connect_actions, connect_menus},
  tree::Tree,
};
use crate::{Result, appmenu::MenuRef, menu::MenuItem};

const MAX_DEPTH: usize = 16;

pub(crate) fn read_menu(connection: &Connection, menu: &MenuRef, actions: &OwnedObjectPath) -> Result<Vec<MenuItem>> {
  Ok(zbus::block_on(read(connection, menu, actions))?)
}

pub(crate) async fn has_items(connection: &Connection, menu: &MenuRef) -> bool {
  match connect_menus(connection, &menu.service, &menu.path).await {
    Ok(proxy) => root_has_items(&proxy).await,
    Err(_) => false,
  }
}

async fn read(connection: &Connection, menu: &MenuRef, actions: &OwnedObjectPath) -> zbus::Result<Vec<MenuItem>> {
  let menus = fetch_menus(&connect_menus(connection, &menu.service, &menu.path).await?).await?;
  let states = connect_actions(connection, &menu.service, actions)
    .await?
    .describe_all()
    .await?;
  let tree = Tree {
    menus: &menus,
    states: &states,
  };
  Ok(tree.items_of(ROOT, MAX_DEPTH))
}
