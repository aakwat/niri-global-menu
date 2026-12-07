use zbus::Connection;

use crate::{Result, appmenu::MenuRef, dbusmenu::activate};

#[derive(Clone)]
pub struct Activator {
  connection: Connection,
}

impl Activator {
  pub(super) fn new(connection: Connection) -> Self {
    Self { connection }
  }

  pub fn activate(&self, menu: &MenuRef, item_id: i32) -> Result<()> {
    activate(&self.connection, menu, item_id)
  }
}
