use zbus::{OwnedObjectPath, names::OwnedUniqueName};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRef {
  pub service: OwnedUniqueName,
  pub path: OwnedObjectPath,
}
