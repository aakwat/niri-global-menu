#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
  Separator,
  Entry(MenuEntry),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
  pub id: i32,
  pub label: String,
  pub enabled: bool,
  pub checked: Option<bool>,
  pub children: Vec<MenuItem>,
}
