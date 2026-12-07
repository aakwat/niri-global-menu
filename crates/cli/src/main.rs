use std::process::ExitCode;

use niri_global_menu_core::{Result, niri::FocusChanges};

fn run() -> Result<()> {
  for change in FocusChanges::connect()? {
    match change? {
      Some(window) => println!(
        "focused: window {} app_id={} pid={}",
        window.id,
        window.app_id.as_deref().unwrap_or("-"),
        window.pid.map_or_else(|| "-".to_owned(), |pid| pid.to_string()),
      ),
      None => println!("focused: none"),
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
