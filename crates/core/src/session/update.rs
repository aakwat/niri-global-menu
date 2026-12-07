use crate::{appmenu::MenuRef, dbusmenu::MenuItem, niri::FocusedWindow};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownMenu {
  pub source: MenuRef,
  pub items: Vec<MenuItem>,
}

#[derive(Debug, Clone)]
pub struct Update {
  pub window: Option<FocusedWindow>,
  pub menu: Option<ShownMenu>,
}
