use std::{io, sync::mpsc::Sender, thread};

use niri_global_menu_core::{
  Result,
  session::{Session, Update},
};

pub enum Event {
  Update(Update),
  Activate(i32),
}

pub fn forward_updates(mut session: Session, events: Sender<Result<Event>>) {
  thread::spawn(move || {
    loop {
      let update = session.next_update();
      let failed = update.is_err();
      if events.send(update.map(Event::Update)).is_err() || failed {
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
