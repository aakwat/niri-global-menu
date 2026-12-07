use std::collections::HashMap;

use zbus::{Connection, OwnedObjectPath, Variant, names::OwnedUniqueName};

use super::proxy::connect_actions;
use crate::Result;

pub(crate) fn activate(
  connection: &Connection,
  service: &OwnedUniqueName,
  actions: &OwnedObjectPath,
  name: &str,
  target: Option<&str>,
) -> Result<()> {
  Ok(zbus::block_on(send(connection, service, actions, name, target))?)
}

async fn send(
  connection: &Connection,
  service: &OwnedUniqueName,
  actions: &OwnedObjectPath,
  name: &str,
  target: Option<&str>,
) -> zbus::Result<()> {
  let parameter: Vec<Variant<'_>> = target.map(Variant::from).into_iter().collect();
  let no_platform_data = HashMap::new();
  connect_actions(connection, service, actions)
    .await?
    .activate(name, &parameter, no_platform_data)
    .await
}
