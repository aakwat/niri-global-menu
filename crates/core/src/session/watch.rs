use std::{
  sync::mpsc::{self, Receiver, Sender},
  thread,
};

use super::{Activator, ShownMenu, Update};
use crate::{
  Error, Result,
  appmenu::{MenuLocator, MenuRef},
  dbusmenu::{forward_menu_changes, prime_menu, read_menu},
  niri::{FocusChanges, FocusedWindow},
};

enum Change {
  Focus(Option<FocusedWindow>),
  Menus,
  MenuContent(MenuRef),
}

pub struct Session {
  menus: MenuLocator,
  changes: Receiver<Result<Change>>,
  focused: Option<FocusedWindow>,
  located: Option<MenuRef>,
}

impl Session {
  pub fn start() -> Result<Self> {
    let (changes_tx, changes) = mpsc::channel();

    let menus_tx = changes_tx.clone();
    let menus = MenuLocator::start(move || {
      let _ = menus_tx.send(Ok(Change::Menus));
    })?;
    let content_tx = changes_tx.clone();
    forward_menu_changes(menus.connection(), move |menu| {
      let _ = content_tx.send(Ok(Change::MenuContent(menu)));
    })?;
    forward_focus_changes(FocusChanges::connect()?, changes_tx);

    Ok(Self {
      menus,
      changes,
      focused: None,
      located: None,
    })
  }

  pub fn activator(&self) -> Activator {
    Activator::new(self.menus.connection().clone())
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
      Change::MenuContent(menu) => self.located.as_ref() == Some(&menu),
    }
  }

  fn shown_menu(&mut self) -> Result<Option<ShownMenu>> {
    let located = self.locate_focused_menu()?;
    let newly_located = located != self.located;
    self.located = located;
    let Some(source) = self.located.clone() else {
      return Ok(None);
    };
    // LibreOffice answers every AboutToShow with a change signal, so priming
    // on each re-read would loop forever.
    if newly_located {
      let _ = prime_menu(self.menus.connection(), &source);
    }
    let items = read_menu(self.menus.connection(), &source).ok();
    Ok(items.map(|items| ShownMenu { source, items }))
  }

  fn locate_focused_menu(&mut self) -> Result<Option<MenuRef>> {
    let Some(pid) = self.focused.as_ref().and_then(|window| window.pid) else {
      return Ok(None);
    };
    self.menus.locate(pid)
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
