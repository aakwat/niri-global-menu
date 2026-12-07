use std::{
  process::ExitCode,
  sync::mpsc::{self, Sender},
  thread,
};

use niri_global_menu_core::{
  Result,
  appmenu::MenuLocator,
  niri::{FocusChanges, FocusedWindow},
};

enum Event {
  Focus(Option<FocusedWindow>),
  MenusChanged,
}

fn forward_focus_changes(changes: FocusChanges, events: Sender<Result<Event>>) {
  thread::spawn(move || {
    for change in changes {
      let failed = change.is_err();
      if events.send(change.map(Event::Focus)).is_err() || failed {
        break;
      }
    }
  });
}

fn describe(focused: Option<&FocusedWindow>, menus: &MenuLocator) -> Result<String> {
  let Some(window) = focused else {
    return Ok("focused: none".to_owned());
  };
  let menu = match window.pid {
    Some(pid) => menus.locate(pid)?,
    None => None,
  };
  Ok(format!(
    "focused: window {} app_id={} pid={} menu={}",
    window.id,
    window.app_id.as_deref().unwrap_or("-"),
    window.pid.map_or_else(|| "-".to_owned(), |pid| pid.to_string()),
    menu.map_or_else(|| "none".to_owned(), |menu| format!("{} {}", menu.service, menu.path)),
  ))
}

fn run() -> Result<()> {
  let (events_tx, events_rx) = mpsc::channel();

  let menus_tx = events_tx.clone();
  let menus = MenuLocator::start(move || {
    let _ = menus_tx.send(Ok(Event::MenusChanged));
  })?;
  forward_focus_changes(FocusChanges::connect()?, events_tx);

  let mut focused = None;
  for event in events_rx {
    if let Event::Focus(window) = event? {
      focused = window;
    }
    println!("{}", describe(focused.as_ref(), &menus)?);
  }
  Ok(())
}

fn main() -> ExitCode {
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("niri-global-menu: {error}");
      ExitCode::FAILURE
    }
  }
}
