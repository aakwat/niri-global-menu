use std::collections::HashMap;

use zbus::OwnedVariant;

use crate::menu::{ItemAction, MenuEntry, MenuItem, Toggle, icon_name, sanitize_label, shortcut_text};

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

  fn toggle(&self) -> Option<Toggle> {
    let on = self.number("toggle-state") == Some(1);
    match self.text("toggle-type")? {
      "" => None,
      "radio" => Some(Toggle::Radio(on)),
      _ => Some(Toggle::Check(on)),
    }
  }

  fn shortcut(&self) -> Option<String> {
    let alternatives: Vec<Vec<String>> = self.0.get("shortcut")?.try_clone().ok()?.try_into().ok()?;
    shortcut_text(alternatives.first()?.iter().map(String::as_str))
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
    label: sanitize_label(properties.text("label").unwrap_or_default()),
    icon: properties.text("icon-name").and_then(icon_name),
    enabled: properties.flag("enabled").unwrap_or(true),
    toggle: properties.toggle(),
    shortcut: properties.shortcut(),
    action: Some(ItemAction::DBusMenu { id }),
    children: children.into_iter().filter_map(item).collect(),
  }))
}
