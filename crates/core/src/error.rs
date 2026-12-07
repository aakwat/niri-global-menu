use std::io;

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("cannot talk to Niri: {0}")]
  Io(#[from] io::Error),

  #[error("Niri rejected the request: {0}")]
  Niri(String),

  #[error("D-Bus error: {0}")]
  DBus(#[from] zbus::Error),

  #[error("the menu registrar stopped before it started serving")]
  RegistrarStopped,

  #[error("the item does not belong to this menu")]
  ForeignAction,

  #[error("the menu session ended")]
  SessionEnded,
}

pub type Result<T> = std::result::Result<T, Error>;
