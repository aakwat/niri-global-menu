use zbus::proxy;

use super::layout::RawLayout;

#[proxy(interface = "com.canonical.dbusmenu")]
pub(super) trait DBusMenu {
  fn get_layout(&self, parent_id: i32, recursion_depth: i32, property_names: &[&str])
  -> zbus::Result<(u32, RawLayout)>;

  fn about_to_show(&self, id: i32) -> zbus::Result<bool>;
}
