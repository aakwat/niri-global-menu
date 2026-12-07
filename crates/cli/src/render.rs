use std::fmt::Write;

use niri_global_menu_core::dbusmenu::{MenuEntry, MenuItem};

const BAR_SPACING: &str = "   ";
const INDENT: &str = "  ";

pub fn render(items: &[MenuItem]) -> String {
  let mut out = bar(items);
  write_items(&mut out, items, 0);
  out
}

fn bar(items: &[MenuItem]) -> String {
  let labels: Vec<&str> = items
    .iter()
    .filter_map(|item| match item {
      MenuItem::Entry(entry) => Some(entry.label.as_str()),
      MenuItem::Separator => None,
    })
    .collect();
  labels.join(BAR_SPACING)
}

fn write_items(out: &mut String, items: &[MenuItem], depth: usize) {
  let indent = INDENT.repeat(depth);
  for item in items {
    match item {
      MenuItem::Separator => {
        let _ = write!(out, "\n{indent}────");
      }
      MenuItem::Entry(entry) => {
        let _ = write!(out, "\n{indent}{}", entry_line(entry));
        write_items(out, &entry.children, depth + 1);
      }
    }
  }
}

fn entry_line(entry: &MenuEntry) -> String {
  let mark = match entry.checked {
    Some(true) => "[x] ",
    Some(false) => "[ ] ",
    None => "",
  };
  let state = if entry.enabled { "" } else { "  (disabled)" };
  format!("{mark}{}{state}  #{}", entry.label, entry.id)
}
