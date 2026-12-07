use niri_global_menu_core::session::{Activator, FocusedWindow, ShownMenu};

use crate::render::{numbered_actions, render};

pub(crate) fn focus(window: Option<&FocusedWindow>) -> String {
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

pub(crate) fn menu(menu: Option<&ShownMenu>) -> String {
  menu.map_or_else(|| "(no menu)".to_owned(), |menu| render(&menu.items))
}

pub(crate) fn activation(menu: Option<&ShownMenu>, number: usize, activator: &Activator) -> String {
  let Some(menu) = menu else {
    return "no menu has been shown yet".to_owned();
  };
  let actions = numbered_actions(&menu.items);
  let Some(action) = number.checked_sub(1).and_then(|index| actions.get(index)) else {
    return format!("no item is numbered #{number}");
  };
  match activator.activate(&menu.source, action) {
    Ok(()) => format!("activated #{number}"),
    Err(error) => format!("could not activate #{number}: {error}"),
  }
}
