use std::{
  mem,
  sync::mpsc::{self, Receiver, Sender},
  thread,
};

use super::{Activator, ShownMenu, Update};
use crate::{
  Error, Result,
  appmenu::{MenuLocator, MenuRef},
  menu::{ChangeOrigin, forward_menu_changes, prime_menu, read_menu},
  niri::{FocusChanges, FocusedWindow},
};

pub(super) enum Change {
  Focus(Option<FocusedWindow>),
  Menus,
  MenuContent(ChangeOrigin),
  Activated(MenuRef),
}

pub struct Session {
  menus: MenuLocator,
  changes: Receiver<Result<Change>>,
  changes_tx: Sender<Result<Change>>,
  focused: Option<FocusedWindow>,
  located: Option<MenuRef>,
  needs_priming: bool,
}

impl Session {
  pub fn start() -> Result<Self> {
    let (changes_tx, changes) = mpsc::channel();

    let menus_tx = changes_tx.clone();
    let menus = MenuLocator::start(move || {
      let _ = menus_tx.send(Ok(Change::Menus));
    })?;
    let content_tx = changes_tx.clone();
    forward_menu_changes(menus.connection(), move |origin| {
      let _ = content_tx.send(Ok(Change::MenuContent(origin)));
    })?;
    forward_focus_changes(FocusChanges::connect()?, changes_tx.clone());

    Ok(Self {
      menus,
      changes,
      changes_tx,
      focused: None,
      located: None,
      needs_priming: false,
    })
  }

  pub fn activator(&self) -> Activator {
    Activator::new(self.menus.connection().clone(), self.changes_tx.clone())
  }

  /// Blocks until the focused window, the set of known menus, or the shown menu's content changes.
  pub fn next_update(&mut self) -> Result<Update> {
    while !self.apply_pending_changes()? {}
    Ok(Update {
      window: self.focused.clone(),
      menu: self.shown_menu()?,
    })
  }

  fn apply_pending_changes(&mut self) -> Result<bool> {
    let mut relevant = self.apply(self.changes.recv().map_err(|_| Error::SessionEnded)??);
    while let Ok(change) = self.changes.try_recv() {
      relevant |= self.apply(change?);
    }
    Ok(relevant)
  }

  fn apply(&mut self, change: Change) -> bool {
    match change {
      Change::Focus(window) => {
        self.focused = window;
        true
      }
      Change::Menus => true,
      Change::MenuContent(origin) => self.located.as_ref().is_some_and(|menu| origin.concerns(menu)),
      Change::Activated(menu) => {
        let is_shown = self.located.as_ref() == Some(&menu);
        self.needs_priming |= is_shown;
        is_shown
      }
    }
  }

  fn shown_menu(&mut self) -> Result<Option<ShownMenu>> {
    let located = self.locate_focused_menu()?;
    let newly_located = located != self.located;
    self.located = located;
    let Some(source) = self.located.clone() else {
      return Ok(None);
    };
    // Priming makes LibreOffice signal a change, so priming on every re-read
    // would never settle.
    if newly_located || mem::take(&mut self.needs_priming) {
      let _ = prime_menu(self.menus.connection(), &source);
    }
    let items = read_menu(self.menus.connection(), &source).ok();
    Ok(items.map(|items| ShownMenu { source, items }))
  }

  fn locate_focused_menu(&mut self) -> Result<Option<MenuRef>> {
    let Some(window) = self.focused.as_ref() else {
      return Ok(None);
    };
    self.menus.locate(window)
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
