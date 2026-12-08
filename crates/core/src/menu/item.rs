use std::sync::Arc;

use zbus::{OwnedVariant, Variant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
  Separator,
  Entry(MenuEntry),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
  pub label: String,
  /// Theme icon names in the app's order of preference.
  pub icons: Vec<String>,
  pub enabled: bool,
  pub toggle: Option<Toggle>,
  pub shortcut: Option<String>,
  pub action: Option<ItemAction>,
  pub children: Vec<MenuItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggle {
  Check(bool),
  Radio(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemAction {
  DBusMenu { id: i32 },
  Gtk { name: String, target: Option<ActionTarget> },
}

// `Arc` because `OwnedVariant::clone` panics when duplicating a file
// descriptor fails, and the value comes from another process.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionTarget(Arc<OwnedVariant>);

// `Variant` is `Eq`; `OwnedVariant` only derives `PartialEq`.
impl Eq for ActionTarget {}

impl ActionTarget {
  pub(crate) fn copy_of(value: &Variant<'_>) -> Option<Self> {
    Some(Self(Arc::new(OwnedVariant::try_from(value).ok()?)))
  }

  pub(crate) fn value(&self) -> &OwnedVariant {
    &self.0
  }
}
