use niri_global_menu_core::{
  appmenu::{MenuLocator, MenuRef},
  dbusmenu::{activate, read_menu},
  niri::FocusedWindow,
};

use crate::render::render;

pub fn focus(window: Option<&FocusedWindow>) -> String {
  let Some(window) = window else {
    return "focused: none".to_owned();
  };
  format!(
    "focused: window {} app_id={} pid={}",
    window.id,
    window.app_id.as_deref().unwrap_or("-"),
    window.pid.map_or_else(|| "-".to_owned(), |pid| pid.to_string()),
  )
}

pub fn menu(menu: Option<&MenuRef>, menus: &MenuLocator) -> String {
  let Some(menu) = menu else {
    return "(no menu)".to_owned();
  };
  match read_menu(menus.connection(), menu) {
    Ok(items) => render(&items),
    Err(error) => format!("(no menu: {error})"),
  }
}

pub fn activation(menu: Option<&MenuRef>, item_id: i32, menus: &MenuLocator) -> String {
  let Some(menu) = menu else {
    return "no menu has been shown yet".to_owned();
  };
  match activate(menus.connection(), menu, item_id) {
    Ok(()) => format!("activated #{item_id}"),
    Err(error) => format!("could not activate #{item_id}: {error}"),
  }
}
