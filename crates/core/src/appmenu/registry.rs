use std::{
  collections::HashMap,
  sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use super::MenuRef;

struct Registration {
  window_id: u32,
  menu: MenuRef,
}

type ByPid = HashMap<u32, Vec<Registration>>;

#[derive(Clone, Default)]
pub(super) struct MenuRegistry {
  by_pid: Arc<Mutex<ByPid>>,
}

impl MenuRegistry {
  pub(super) fn menu_for_pid(&self, pid: u32) -> Option<MenuRef> {
    match self.lock().get(&pid)?.as_slice() {
      [only] => Some(only.menu.clone()),
      // Several registered windows in one process cannot be told apart by
      // pid, and showing another window's menu would be worse than none.
      _ => None,
    }
  }

  pub(super) fn register(&self, pid: u32, window_id: u32, menu: MenuRef) {
    let mut by_pid = self.lock();
    let registrations = by_pid.entry(pid).or_default();
    registrations.retain(|registration| registration.window_id != window_id);
    registrations.push(Registration { window_id, menu });
  }

  pub(super) fn unregister(&self, service: &str, window_id: u32) -> bool {
    self
      .remove_where(|registration| registration.window_id == window_id && registration.menu.service.as_str() == service)
  }

  pub(super) fn forget_service(&self, service: &str) -> bool {
    self.remove_where(|registration| registration.menu.service.as_str() == service)
  }

  fn remove_where(&self, matches: impl Fn(&Registration) -> bool) -> bool {
    let mut removed = false;
    self.lock().retain(|_, registrations| {
      let before = registrations.len();
      registrations.retain(|registration| !matches(registration));
      removed |= registrations.len() != before;
      !registrations.is_empty()
    });
    removed
  }

  fn lock(&self) -> MutexGuard<'_, ByPid> {
    self.by_pid.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
