use std::collections::HashMap;

use zbus::{Connection, OwnedObjectPath, OwnedVariant, Signature, Variant, names::OwnedUniqueName, proxy};

pub(crate) const ACTIONS_INTERFACE: &str = "org.gtk.Actions";

pub(super) type Attributes = HashMap<String, OwnedVariant>;
pub(super) type MenuId = (u32, u32);
pub(super) type ActionState = (bool, Signature, Vec<OwnedVariant>);

#[proxy(interface = "org.gtk.Menus")]
pub(super) trait Menus {
  fn start(&self, groups: &[u32]) -> zbus::Result<Vec<(u32, u32, Vec<Attributes>)>>;

  fn end(&self, groups: &[u32]) -> zbus::Result<()>;
}

#[proxy(interface = "org.gtk.Actions")]
pub(super) trait Actions {
  fn describe_all(&self) -> zbus::Result<HashMap<String, ActionState>>;

  fn set_state(&self, name: &str, value: &Variant<'_>, platform_data: HashMap<&str, Variant<'_>>) -> zbus::Result<()>;

  fn activate(
    &self,
    name: &str,
    parameter: &[&OwnedVariant],
    platform_data: HashMap<&str, Variant<'_>>,
  ) -> zbus::Result<()>;
}

pub(super) async fn connect_menus(
  connection: &Connection,
  service: &OwnedUniqueName,
  path: &OwnedObjectPath,
) -> zbus::Result<MenusProxy<'static>> {
  MenusProxy::builder(connection)
    .destination(service.clone())
    .path(path.clone())
    .build()
    .await
}

pub(super) async fn connect_actions(
  connection: &Connection,
  service: &OwnedUniqueName,
  path: &OwnedObjectPath,
) -> zbus::Result<ActionsProxy<'static>> {
  ActionsProxy::builder(connection)
    .destination(service.clone())
    .path(path.clone())
    .build()
    .await
}
