use zbus::{OwnedObjectPath, names::OwnedUniqueName};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRef {
  pub(crate) service: OwnedUniqueName,
  pub(crate) path: OwnedObjectPath,
  pub(crate) protocol: Protocol,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Protocol {
  DBusMenu,
  GtkMenus { actions: OwnedObjectPath },
}
