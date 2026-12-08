use super::MenuItem;

// Apps publish separators around items they hide, so dropping the hidden items
// leaves separators at the edges of a menu or next to each other.
pub(super) fn without_stray_separators(items: Vec<MenuItem>) -> Vec<MenuItem> {
  let mut kept: Vec<MenuItem> = Vec::with_capacity(items.len());
  for item in items {
    match item {
      MenuItem::Separator => {
        if matches!(kept.last(), Some(MenuItem::Entry(_))) {
          kept.push(MenuItem::Separator);
        }
      }
      MenuItem::Entry(mut entry) => {
        entry.children = without_stray_separators(entry.children);
        kept.push(MenuItem::Entry(entry));
      }
    }
  }
  if matches!(kept.last(), Some(MenuItem::Separator)) {
    kept.pop();
  }
  kept
}

#[cfg(test)]
mod tests {
  use super::without_stray_separators;
  use crate::menu::{MenuEntry, MenuItem};

  fn entry(label: &str, children: Vec<MenuItem>) -> MenuItem {
    MenuItem::Entry(MenuEntry {
      label: label.to_owned(),
      icons: Vec::new(),
      enabled: true,
      toggle: None,
      shortcut: None,
      action: None,
      children,
    })
  }

  #[test]
  fn keeps_only_separators_between_two_entries() {
    use MenuItem::Separator;

    let history = entry("History", vec![entry("Search History", vec![]), Separator, Separator]);
    let items = vec![
      Separator,
      history,
      Separator,
      Separator,
      entry("Help", vec![]),
      Separator,
    ];

    assert_eq!(
      without_stray_separators(items),
      vec![
        entry("History", vec![entry("Search History", vec![])]),
        Separator,
        entry("Help", vec![]),
      ]
    );
  }
}
