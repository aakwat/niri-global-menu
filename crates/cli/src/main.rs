mod render;

use std::{
  process::ExitCode,
  sync::mpsc::{self, Sender},
  thread,
};

use niri_global_menu_core::{
  Result,
  appmenu::MenuLocator,
  dbusmenu::read_menu,
  niri::{FocusChanges, FocusedWindow},
};

use crate::render::render;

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

fn header(window: &FocusedWindow) -> String {
  format!(
    "focused: window {} app_id={} pid={}",
    window.id,
    window.app_id.as_deref().unwrap_or("-"),
    window.pid.map_or_else(|| "-".to_owned(), |pid| pid.to_string()),
  )
}

fn menu_text(window: &FocusedWindow, menus: &MenuLocator) -> Result<String> {
  let menu = match window.pid {
    Some(pid) => menus.locate(pid)?,
    None => None,
  };
  let Some(menu) = menu else {
    return Ok("(no menu)".to_owned());
  };
  Ok(match read_menu(menus.connection(), &menu) {
    Ok(items) => render(&items),
    Err(error) => format!("(no menu: {error})"),
  })
}

fn report(focused: Option<&FocusedWindow>, menus: &MenuLocator) -> Result<String> {
  match focused {
    Some(window) => Ok(format!("{}\n{}\n", header(window), menu_text(window, menus)?)),
    None => Ok("focused: none\n".to_owned()),
  }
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
    println!("{}", report(focused.as_ref(), &menus)?);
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
