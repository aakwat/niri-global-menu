use std::{
  sync::{Mutex, MutexGuard, Once, PoisonError},
  thread,
};

use async_channel::{Receiver, Sender};
use niri_global_menu_core::{
  Result,
  menu::{ItemAction, MenuRef},
  session::{Activator, Session, ShownMenu},
};

type Menu = Option<ShownMenu>;

struct Hub {
  latest: Menu,
  subscribers: Vec<Sender<Menu>>,
  activator: Option<Activator>,
}

static HUB: Mutex<Hub> = Mutex::new(Hub {
  latest: None,
  subscribers: Vec::new(),
  activator: None,
});
static WORKER: Once = Once::new();

pub(crate) fn subscribe() -> Receiver<Menu> {
  WORKER.call_once(|| {
    thread::spawn(run_worker);
  });

  let (sender, receiver) = async_channel::unbounded();
  let mut hub = hub();
  let _ = sender.try_send(hub.latest.clone());
  hub.subscribers.push(sender);
  receiver
}

pub(crate) fn activate(source: MenuRef, action: ItemAction) {
  let Some(activator) = hub().activator.clone() else {
    return;
  };
  thread::spawn(move || {
    if let Err(error) = activator.activate(&source, &action) {
      eprintln!("niri-global-menu: {error}");
    }
  });
}

fn run_worker() {
  if let Err(error) = publish_updates() {
    eprintln!("niri-global-menu: {error}");
  }
  hub().activator = None;
  publish(None);
}

fn publish_updates() -> Result<()> {
  let mut session = Session::start()?;
  hub().activator = Some(session.activator());
  loop {
    publish(session.next_update()?.menu);
  }
}

fn publish(menu: Menu) {
  let mut hub = hub();
  if hub.latest == menu {
    return;
  }
  hub
    .subscribers
    .retain(|subscriber| subscriber.try_send(menu.clone()).is_ok());
  hub.latest = menu;
}

fn hub() -> MutexGuard<'static, Hub> {
  HUB.lock().unwrap_or_else(PoisonError::into_inner)
}
