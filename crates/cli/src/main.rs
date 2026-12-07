#![forbid(unsafe_code)]

mod events;
mod render;
mod report;

use std::{process::ExitCode, sync::mpsc};

use niri_global_menu_core::{Result, session::Session};

use crate::events::{Event, forward_typed_item_ids, forward_updates};

fn run() -> Result<()> {
  let session = Session::start()?;
  let activator = session.activator();

  let (events_tx, events_rx) = mpsc::channel();
  forward_updates(session, events_tx.clone());
  forward_typed_item_ids(events_tx);

  let mut last_menu = None;
  for event in events_rx {
    match event? {
      Event::Update(update) => {
        println!(
          "{}\n{}\n",
          report::focus(update.window.as_ref()),
          report::menu(update.menu.as_ref())
        );
        last_menu = update.menu.map(|menu| menu.source).or(last_menu);
      }
      Event::Activate(item_id) => {
        println!("{}\n", report::activation(last_menu.as_ref(), item_id, &activator));
      }
    }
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
