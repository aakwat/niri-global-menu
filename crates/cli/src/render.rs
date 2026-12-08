use std::fmt::Write;

use niri_global_menu_core::menu::{ItemAction, MenuEntry, MenuItem, Toggle};

const BAR_SPACING: &str = "   ";
const INDENT: &str = "  ";

pub(crate) fn render(items: &[MenuItem]) -> String {
  let mut out = bar(items);
  write_items(&mut out, items, 0, &mut 0);
  out
}

/// Returns the actions in the order `render` numbers them, starting at 1.
pub(crate) fn numbered_actions(items: &[MenuItem]) -> Vec<&ItemAction> {
  let mut actions = Vec::new();
  for entry in items.iter().filter_map(as_entry) {
    actions.extend(&entry.action);
    actions.extend(numbered_actions(&entry.children));
  }
  actions
}

fn bar(items: &[MenuItem]) -> String {
  let labels: Vec<&str> = items
    .iter()
    .filter_map(as_entry)
    .map(|entry| entry.label.as_str())
    .collect();
  labels.join(BAR_SPACING)
}

fn write_items(out: &mut String, items: &[MenuItem], depth: usize, numbered: &mut usize) {
  let indent = INDENT.repeat(depth);
  for item in items {
    match item {
      MenuItem::Separator => {
        let _ = write!(out, "\n{indent}────");
      }
      MenuItem::Entry(entry) => {
        let _ = write!(out, "\n{indent}{}", entry_line(entry, numbered));
        write_items(out, &entry.children, depth + 1, numbered);
      }
    }
  }
}

fn entry_line(entry: &MenuEntry, numbered: &mut usize) -> String {
  let mark = match entry.toggle {
    Some(Toggle::Check(true)) => "[x] ",
    Some(Toggle::Check(false)) => "[ ] ",
    Some(Toggle::Radio(true)) => "(x) ",
    Some(Toggle::Radio(false)) => "( ) ",
    None => "",
  };
  let state = if entry.enabled { "" } else { "  (disabled)" };
  let number = entry.action.as_ref().map_or_else(String::new, |_| {
    *numbered += 1;
    format!("  #{numbered}")
  });
  let shortcut = entry
    .shortcut
    .as_ref()
    .map_or_else(String::new, |shortcut| format!("  ({shortcut})"));
  let icons = if entry.icons.is_empty() {
    String::new()
  } else {
    format!("  [{}]", entry.icons.join(", "))
  };
  format!("{mark}{}{icons}{shortcut}{state}{number}", entry.label)
}

fn as_entry(item: &MenuItem) -> Option<&MenuEntry> {
  match item {
    MenuItem::Entry(entry) => Some(entry),
    MenuItem::Separator => None,
  }
}
