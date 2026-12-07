use zbus::Connection;

use crate::{
  Result,
  appmenu::MenuRef,
  menu::{ItemAction, activate},
};

#[derive(Clone)]
pub struct Activator {
  connection: Connection,
}

impl Activator {
  pub(super) fn new(connection: Connection) -> Self {
    Self { connection }
  }

  pub fn activate(&self, menu: &MenuRef, action: &ItemAction) -> Result<()> {
    activate(&self.connection, menu, action)
  }
}
