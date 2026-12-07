use zbus::Connection;

use super::{MenuRef, MenuRegistry, probe::find_menubar, service::spawn_registrar};
use crate::Result;

pub struct MenuLocator {
  connection: Connection,
  registry: MenuRegistry,
}

impl MenuLocator {
  pub fn start(on_change: impl Fn() + Send + Sync + 'static) -> Result<Self> {
    let registry = MenuRegistry::default();
    let connection = spawn_registrar(registry.clone(), on_change)?;
    Ok(Self { connection, registry })
  }

  pub fn connection(&self) -> &Connection {
    &self.connection
  }

  pub fn locate(&self, pid: u32) -> Result<Option<MenuRef>> {
    if let Some(menu) = self.registry.menu_for_pid(pid) {
      return Ok(Some(menu));
    }
    Ok(zbus::block_on(find_menubar(&self.connection, pid))?)
  }
}
