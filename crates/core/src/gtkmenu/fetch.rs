use std::collections::HashMap;

use super::proxy::{Attributes, MenuId, MenusProxy};

pub(super) type Menus = HashMap<MenuId, Vec<Attributes>>;

pub(super) const ROOT: MenuId = (0, 0);
const MAX_GROUPS: usize = 512;
const SECTION: &str = ":section";
const SUBMENU: &str = ":submenu";

pub(super) async fn fetch_menus(proxy: &MenusProxy<'_>) -> zbus::Result<Menus> {
  let mut subscribed = Vec::new();
  let menus = fetch_reachable(proxy, &mut subscribed).await;
  // Start subscribes the caller to each group until a matching End.
  let _ = proxy.end(&subscribed).await;
  menus
}

pub(super) async fn root_has_items(proxy: &MenusProxy<'_>) -> bool {
  let root_group = [ROOT.0];
  let started = proxy.start(&root_group).await;
  let _ = proxy.end(&root_group).await;
  started.is_ok_and(|menus| menus.iter().any(|(_, _, items)| !items.is_empty()))
}

async fn fetch_reachable(proxy: &MenusProxy<'_>, subscribed: &mut Vec<u32>) -> zbus::Result<Menus> {
  let mut menus = Menus::new();
  let mut pending = vec![ROOT.0];
  while !pending.is_empty() && subscribed.len() < MAX_GROUPS {
    pending.truncate(MAX_GROUPS - subscribed.len());
    subscribed.extend(&pending);
    let started = proxy.start(&pending).await?;
    pending.clear();
    for (group, menu, items) in started {
      for (linked_group, _) in items.iter().flat_map(links) {
        if !subscribed.contains(&linked_group) && !pending.contains(&linked_group) {
          pending.push(linked_group);
        }
      }
      menus.insert((group, menu), items);
    }
  }
  Ok(menus)
}

pub(super) fn section_of(item: &Attributes) -> Option<MenuId> {
  link(item, SECTION)
}

pub(super) fn submenu_of(item: &Attributes) -> Option<MenuId> {
  link(item, SUBMENU)
}

pub(super) fn text<'a>(item: &'a Attributes, key: &str) -> Option<&'a str> {
  item.get(key)?.downcast_ref().ok()
}

// A menu names an action with its group's scope, as in "win.save"; the group itself lists it bare.
pub(super) fn action_name<'a>(item: &'a Attributes, key: &str) -> Option<&'a str> {
  let scoped = text(item, key)?;
  Some(scoped.split_once('.').map_or(scoped, |(_scope, name)| name))
}

fn links(item: &Attributes) -> impl Iterator<Item = MenuId> {
  [section_of(item), submenu_of(item)].into_iter().flatten()
}

fn link(item: &Attributes, kind: &str) -> Option<MenuId> {
  item.get(kind)?.try_clone().ok()?.try_into().ok()
}
