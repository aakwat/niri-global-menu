use std::{
  sync::mpsc::{self, Receiver, Sender},
  thread,
};

use super::{Activator, ShownMenu, Update};
use crate::{
  Error, Result,
  appmenu::MenuLocator,
  dbusmenu::read_menu,
  niri::{FocusChanges, FocusedWindow},
};

enum Change {
  Focus(Option<FocusedWindow>),
  Menus,
}

pub struct Session {
  menus: MenuLocator,
  changes: Receiver<Result<Change>>,
  focused: Option<FocusedWindow>,
}

impl Session {
  pub fn start() -> Result<Self> {
    let (changes_tx, changes) = mpsc::channel();

    let menus_tx = changes_tx.clone();
    let menus = MenuLocator::start(move || {
      let _ = menus_tx.send(Ok(Change::Menus));
    })?;
    forward_focus_changes(FocusChanges::connect()?, changes_tx);

    Ok(Self {
      menus,
      changes,
      focused: None,
    })
  }

  pub fn activator(&self) -> Activator {
    Activator::new(self.menus.connection().clone())
  }

  /// Blocks until the focused window or the set of known menus changes.
  pub fn next_update(&mut self) -> Result<Update> {
    match self.changes.recv().map_err(|_| Error::SessionEnded)?? {
      Change::Focus(window) => self.focused = window,
      Change::Menus => {}
    }
    Ok(Update {
      window: self.focused.clone(),
      menu: self.shown_menu()?,
    })
  }

  fn shown_menu(&mut self) -> Result<Option<ShownMenu>> {
    let Some(pid) = self.focused.as_ref().and_then(|window| window.pid) else {
      return Ok(None);
    };
    let Some(source) = self.menus.locate(pid)? else {
      return Ok(None);
    };
    let items = read_menu(self.menus.connection(), &source).ok();
    Ok(items.map(|items| ShownMenu { source, items }))
  }
}

fn forward_focus_changes(focus_changes: FocusChanges, changes: Sender<Result<Change>>) {
  thread::spawn(move || {
    for change in focus_changes {
      let failed = change.is_err();
      if changes.send(change.map(Change::Focus)).is_err() || failed {
        break;
      }
    }
  });
}
