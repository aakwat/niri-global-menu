use zbus::{Connection, Variant, proxy};

use super::layout::RawLayout;
use crate::appmenu::MenuRef;

pub(crate) const INTERFACE: &str = "com.canonical.dbusmenu";

#[proxy(interface = "com.canonical.dbusmenu")]
pub(super) trait DBusMenu {
  fn get_layout(&self, parent_id: i32, recursion_depth: i32, property_names: &[&str])
  -> zbus::Result<(u32, RawLayout)>;

  fn about_to_show(&self, id: i32) -> zbus::Result<bool>;

  fn event(&self, id: i32, event_id: &str, data: &Variant<'_>, timestamp: u32) -> zbus::Result<()>;
}

pub(super) async fn connect(connection: &Connection, menu: &MenuRef) -> zbus::Result<DBusMenuProxy<'static>> {
  DBusMenuProxy::builder(connection)
    .destination(menu.service.clone())
    .path(menu.path.clone())
    .build()
    .await
}
