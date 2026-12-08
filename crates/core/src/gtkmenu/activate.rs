use std::collections::HashMap;

use zbus::{Connection, OwnedObjectPath, OwnedVariant, names::OwnedUniqueName};

use super::proxy::connect_actions;
use crate::{Result, menu::ActionTarget};

pub(crate) fn activate(
  connection: &Connection,
  service: &OwnedUniqueName,
  actions: &OwnedObjectPath,
  name: &str,
  target: Option<&ActionTarget>,
) -> Result<()> {
  Ok(zbus::block_on(send(connection, service, actions, name, target))?)
}

async fn send(
  connection: &Connection,
  service: &OwnedUniqueName,
  actions: &OwnedObjectPath,
  name: &str,
  target: Option<&ActionTarget>,
) -> zbus::Result<()> {
  let parameter: Vec<&OwnedVariant> = target.map(ActionTarget::value).into_iter().collect();
  let no_platform_data = HashMap::new();
  connect_actions(connection, service, actions)
    .await?
    .activate(name, &parameter, no_platform_data)
    .await
}
