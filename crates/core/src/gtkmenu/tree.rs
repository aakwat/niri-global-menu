use std::collections::HashMap;

use zbus::{OwnedVariant, Variant};

use super::{
  fetch::{Menus, action_name, section_of, submenu_of, text},
  proxy::{ActionState, Attributes, MenuId},
};
use crate::menu::{ActionTarget, ItemAction, MenuEntry, MenuItem, Toggle, icon_names, sanitize_label, shortcut_text};

const LABEL: &str = "label";
const ACTION: &str = "action";
const TARGET: &str = "target";
const ACCELERATOR: &str = "accel";
const ICON: &str = "icon";
const THEMED_ICON: &str = "themed";

pub(super) struct Tree<'a> {
  pub(super) menus: &'a Menus,
  pub(super) states: &'a HashMap<String, ActionState>,
}

impl Tree<'_> {
  pub(super) fn items_of(&self, menu: MenuId, depth: usize) -> Vec<MenuItem> {
    let mut items = Vec::new();
    let Some(deeper) = depth.checked_sub(1) else {
      return items;
    };
    for attributes in self.menus.get(&menu).into_iter().flatten() {
      if let Some(section) = section_of(attributes) {
        let section_items = self.items_of(section, deeper);
        if !items.is_empty() && !section_items.is_empty() {
          items.push(MenuItem::Separator);
        }
        items.extend(section_items);
      } else if let Some(entry) = self.entry(attributes, deeper) {
        items.push(MenuItem::Entry(entry));
      }
    }
    items
  }

  fn entry(&self, attributes: &Attributes, depth: usize) -> Option<MenuEntry> {
    let label = sanitize_label(text(attributes, LABEL)?);
    if let Some(submenu) = submenu_of(attributes) {
      return Some(MenuEntry {
        label,
        icons: icons_of(attributes),
        enabled: true,
        toggle: None,
        shortcut: None,
        action: None,
        children: self.items_of(submenu, depth),
      });
    }
    let name = action_name(attributes, ACTION)?;
    let target = match attributes.get(TARGET) {
      Some(target) => Some(ActionTarget::copy_of(target)?),
      None => None,
    };
    let state = self.states.get(name);
    Some(MenuEntry {
      label,
      icons: icons_of(attributes),
      enabled: state.is_some_and(|(enabled, ..)| *enabled),
      toggle: state.and_then(|(_, _, state)| toggle(state.first()?, target.as_ref())),
      shortcut: text(attributes, ACCELERATOR).and_then(|accelerator| shortcut_text(keys_of(accelerator))),
      action: Some(ItemAction::Gtk {
        name: name.to_owned(),
        target,
      }),
      children: Vec::new(),
    })
  }
}

// GIO serialises a themed icon as ("themed", [names]); a bare string is the
// short form for a single name.
fn icons_of(attributes: &Attributes) -> Vec<String> {
  if let Some(name) = text(attributes, ICON) {
    return icon_names([name]);
  }
  let names = themed_names(attributes).unwrap_or_default();
  icon_names(names.iter().map(String::as_str))
}

fn themed_names(attributes: &Attributes) -> Option<Vec<String>> {
  let (kind, names): (String, OwnedVariant) = attributes.get(ICON)?.try_clone().ok()?.try_into().ok()?;
  if kind != THEMED_ICON {
    return None;
  }
  Variant::from(names).downcast().ok()
}

// A GTK accelerator wraps each modifier in angle brackets, as in "<Primary><Shift>s".
fn keys_of(accelerator: &str) -> impl Iterator<Item = &str> {
  accelerator.split(['<', '>']).filter(|key| !key.is_empty())
}

// A non-boolean state holds the target of the group's chosen item.
fn toggle(state: &OwnedVariant, target: Option<&ActionTarget>) -> Option<Toggle> {
  if let Ok(on) = state.downcast_ref::<bool>() {
    return Some(Toggle::Check(on));
  }
  Some(Toggle::Radio(state == target?.value()))
}

#[cfg(test)]
mod tests {
  use zbus::{OwnedVariant, Variant};

  use super::toggle;
  use crate::menu::{ActionTarget, Toggle};

  fn owned(value: Variant<'_>) -> OwnedVariant {
    OwnedVariant::try_from(value).expect("basic types hold no file descriptor")
  }

  fn target(value: Variant<'_>) -> ActionTarget {
    ActionTarget::copy_of(&value).expect("basic types hold no file descriptor")
  }

  #[test]
  fn boolean_state_is_a_check_and_other_state_is_a_radio() {
    assert_eq!(toggle(&owned(Variant::from(true)), None), Some(Toggle::Check(true)));
    let selected = owned(Variant::from("left"));
    assert_eq!(
      toggle(&selected, Some(&target(Variant::from("left")))),
      Some(Toggle::Radio(true))
    );
    assert_eq!(
      toggle(&selected, Some(&target(Variant::from("right")))),
      Some(Toggle::Radio(false))
    );
    let zoom = owned(Variant::from(2_i32));
    assert_eq!(
      toggle(&zoom, Some(&target(Variant::from(2_i32)))),
      Some(Toggle::Radio(true))
    );
    assert_eq!(toggle(&zoom, None), None);
  }
}
