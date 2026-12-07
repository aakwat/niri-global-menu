mod events;
mod render;
mod report;

use std::{process::ExitCode, sync::mpsc};

use niri_global_menu_core::{
  Result,
  appmenu::{MenuLocator, MenuRef},
  niri::{FocusChanges, FocusedWindow},
};

use crate::events::{Event, forward_focus_changes, forward_typed_item_ids};

fn locate(window: Option<&FocusedWindow>, menus: &MenuLocator) -> Result<Option<MenuRef>> {
  match window.and_then(|window| window.pid) {
    Some(pid) => menus.locate(pid),
    None => Ok(None),
  }
}

fn run() -> Result<()> {
  let (events_tx, events_rx) = mpsc::channel();

  let menus_tx = events_tx.clone();
  let menus = MenuLocator::start(move || {
    let _ = menus_tx.send(Ok(Event::MenusChanged));
  })?;
  forward_focus_changes(FocusChanges::connect()?, events_tx.clone());
  forward_typed_item_ids(events_tx);

  let mut focused = None;
  let mut last_menu = None;
  for event in events_rx {
    match event? {
      Event::Focus(window) => focused = window,
      Event::MenusChanged => {}
      Event::Activate(item_id) => {
        println!("{}\n", report::activation(last_menu.as_ref(), item_id, &menus));
        continue;
      }
    }
    let menu = locate(focused.as_ref(), &menus)?;
    println!(
      "{}\n{}\n",
      report::focus(focused.as_ref()),
      report::menu(menu.as_ref(), &menus)
    );
    last_menu = menu.or(last_menu);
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
