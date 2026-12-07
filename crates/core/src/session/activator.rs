use std::sync::mpsc::Sender;

use zbus::Connection;

use super::watch::Change;
use crate::{
  Result,
  appmenu::MenuRef,
  menu::{ItemAction, activate},
};

#[derive(Clone)]
pub struct Activator {
  connection: Connection,
  changes: Sender<Result<Change>>,
}

impl Activator {
  pub(super) fn new(connection: Connection, changes: Sender<Result<Change>>) -> Self {
    Self { connection, changes }
  }

  pub fn activate(&self, menu: &MenuRef, action: &ItemAction) -> Result<()> {
    activate(&self.connection, menu, action)?;
    let _ = self.changes.send(Ok(Change::Activated(menu.clone())));
    Ok(())
  }
}
