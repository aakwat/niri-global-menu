use std::{io, sync::mpsc::Sender, thread};

use niri_global_menu_core::{
  Result,
  niri::{FocusChanges, FocusedWindow},
};

pub enum Event {
  Focus(Option<FocusedWindow>),
  MenusChanged,
  Activate(i32),
}

pub fn forward_focus_changes(changes: FocusChanges, events: Sender<Result<Event>>) {
  thread::spawn(move || {
    for change in changes {
      let failed = change.is_err();
      if events.send(change.map(Event::Focus)).is_err() || failed {
        break;
      }
    }
  });
}

pub fn forward_typed_item_ids(events: Sender<Result<Event>>) {
  thread::spawn(move || {
    for line in io::stdin().lines().map_while(io::Result::ok) {
      let Ok(item_id) = line.trim().parse() else { continue };
      if events.send(Ok(Event::Activate(item_id))).is_err() {
        break;
      }
    }
  });
}
