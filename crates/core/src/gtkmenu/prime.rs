use std::collections::HashMap;

use zbus::{Connection, OwnedObjectPath, Variant};

use super::{
  fetch::{action_name, fetch_menus},
  proxy::{ActionsProxy, connect_actions, connect_menus},
};
use crate::{Result, appmenu::MenuRef};

const SUBMENU_ACTION: &str = "submenu-action";

pub(crate) fn prime_menu(connection: &Connection, menu: &MenuRef, actions: &OwnedObjectPath) -> Result<()> {
  Ok(zbus::block_on(prime(connection, menu, actions))?)
}

// An application refreshes a submenu's item states only when told the submenu opens.
async fn prime(connection: &Connection, menu: &MenuRef, actions: &OwnedObjectPath) -> zbus::Result<()> {
  let menus = fetch_menus(&connect_menus(connection, &menu.service, &menu.path).await?).await?;
  let actions = connect_actions(connection, &menu.service, actions).await?;
  for item in menus.values().flatten() {
    if let Some(submenu) = action_name(item, SUBMENU_ACTION) {
      let _ = set_open(&actions, submenu, true).await;
      let _ = set_open(&actions, submenu, false).await;
    }
  }
  Ok(())
}

async fn set_open(actions: &ActionsProxy<'_>, submenu: &str, open: bool) -> zbus::Result<()> {
  let no_platform_data = HashMap::new();
  actions.set_state(submenu, &Variant::from(open), no_platform_data).await
}
