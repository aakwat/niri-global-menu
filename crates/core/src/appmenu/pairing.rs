use std::collections::HashMap;

use super::MenuRef;
use crate::niri::FocusedWindow;

#[derive(Default)]
pub(super) struct WindowMenus {
  paired: HashMap<u64, MenuRef>,
}

impl WindowMenus {
  pub(super) fn menu_of(&mut self, window: &FocusedWindow, mut menubars: Vec<MenuRef>) -> Option<MenuRef> {
    if menubars.len() == 1 {
      return menubars.pop();
    }
    // Nothing on D-Bus says which window owns a menubar, but apps number them
    // in window creation order. A pairing is kept because an open dialog has
    // no menubar and makes the counts differ.
    if menubars.len() == window.process_windows.len() {
      let windows = window.process_windows.iter().copied();
      self.paired.extend(windows.zip(menubars.iter().cloned()));
    }
    self
      .paired
      .get(&window.id)
      .filter(|menu| menubars.contains(menu))
      .cloned()
  }
}
