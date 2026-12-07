use std::io;

use niri_ipc::{Event, Request, Response, socket::Socket};

use super::{FocusedWindow, tracker::FocusTracker};
use crate::{Error, Result};

pub(crate) struct FocusChanges {
  read_event: Box<dyn FnMut() -> io::Result<Event> + Send>,
  tracker: FocusTracker,
}

impl FocusChanges {
  pub(crate) fn connect() -> Result<Self> {
    let mut socket = Socket::connect()?;
    match socket.send(Request::EventStream)? {
      Ok(Response::Handled) => Ok(Self {
        read_event: Box::new(socket.read_events()),
        tracker: FocusTracker::default(),
      }),
      Ok(other) => Err(Error::Niri(format!("unexpected reply to EventStream: {other:?}"))),
      Err(message) => Err(Error::Niri(message)),
    }
  }
}

impl Iterator for FocusChanges {
  type Item = Result<Option<FocusedWindow>>;

  fn next(&mut self) -> Option<Self::Item> {
    loop {
      match (self.read_event)() {
        Ok(event) => {
          if self.tracker.apply(event) {
            return Some(Ok(self.tracker.focused().cloned()));
          }
        }
        Err(error) => return Some(Err(error.into())),
      }
    }
  }
}
