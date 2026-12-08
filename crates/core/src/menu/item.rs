#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
  Separator,
  Entry(MenuEntry),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
  pub label: String,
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
  Gtk { name: String, target: Option<String> },
}
