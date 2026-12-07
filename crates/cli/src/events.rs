use std::{io, sync::mpsc::Sender, thread};

use niri_global_menu_core::{
  Result,
  session::{Session, Update},
};

pub(crate) enum Event {
  Update(Update),
  Activate(usize),
}

pub(crate) fn forward_updates(mut session: Session, events: Sender<Result<Event>>) {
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

pub(crate) fn forward_typed_item_numbers(events: Sender<Result<Event>>) {
  thread::spawn(move || {
    for line in io::stdin().lines().map_while(io::Result::ok) {
      let Ok(number) = line.trim().parse() else { continue };
      if events.send(Ok(Event::Activate(number))).is_err() {
        break;
      }
    }
  });
}
