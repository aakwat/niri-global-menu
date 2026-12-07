use std::collections::HashMap;

use zbus::OwnedVariant;

use super::{MenuEntry, MenuItem};

const MAX_LABEL_CHARS: usize = 128;

pub(super) type RawLayout = (i32, HashMap<String, OwnedVariant>, Vec<OwnedVariant>);

struct Properties(HashMap<String, OwnedVariant>);

impl Properties {
  fn text(&self, key: &str) -> Option<&str> {
    self.0.get(key)?.downcast_ref().ok()
  }

  fn flag(&self, key: &str) -> Option<bool> {
    self.0.get(key)?.downcast_ref().ok()
  }

  fn number(&self, key: &str) -> Option<i32> {
    self.0.get(key)?.downcast_ref().ok()
  }

  fn checked(&self) -> Option<bool> {
    self.text("toggle-type").filter(|toggle_type| !toggle_type.is_empty())?;
    Some(self.number("toggle-state") == Some(1))
  }
}

pub(super) fn children_of((_, _, children): RawLayout) -> Vec<MenuItem> {
  children.into_iter().filter_map(item).collect()
}

fn item(raw: OwnedVariant) -> Option<MenuItem> {
  let (id, properties, children) = RawLayout::try_from(raw).ok()?;
  let properties = Properties(properties);
  if properties.flag("visible") == Some(false) {
    return None;
  }
  if properties.text("type") == Some("separator") {
    return Some(MenuItem::Separator);
  }
  Some(MenuItem::Entry(MenuEntry {
    id,
    label: sanitize_label(properties.text("label").unwrap_or_default()),
    enabled: properties.flag("enabled").unwrap_or(true),
    checked: properties.checked(),
    children: children.into_iter().filter_map(item).collect(),
  }))
}

fn sanitize_label(untrusted: &str) -> String {
  let printable: String = untrusted.chars().filter(|character| !character.is_control()).collect();
  strip_mnemonics(&printable).chars().take(MAX_LABEL_CHARS).collect()
}

fn strip_mnemonics(label: &str) -> String {
  label.replace("__", "\0").replace('_', "").replace('\0', "_")
}
