use zbus::Connection;

use super::{
  MenuRef, MenuRegistry, pairing::WindowMenus, pid_cache::PidCache, probe::find_menubars, service::spawn_registrar,
};
use crate::{Result, niri::FocusedWindow};

pub(crate) struct MenuLocator {
  connection: Connection,
  registry: MenuRegistry,
  pids: PidCache,
  window_menus: WindowMenus,
}

impl MenuLocator {
  pub(crate) fn start(on_change: impl Fn() + Send + Sync + 'static) -> Result<Self> {
    let registry = MenuRegistry::default();
    let connection = spawn_registrar(registry.clone(), on_change)?;
    Ok(Self {
      connection,
      registry,
      pids: PidCache::default(),
      window_menus: WindowMenus::default(),
    })
  }

  pub(crate) fn connection(&self) -> &Connection {
    &self.connection
  }

  pub(crate) fn locate(&mut self, window: &FocusedWindow) -> Result<Option<MenuRef>> {
    let Some(pid) = window.pid else {
      return Ok(None);
    };
    if let Some(menu) = self.registry.menu_for_pid(pid) {
      return Ok(Some(menu));
    }
    let menubars = zbus::block_on(find_menubars(&self.connection, &mut self.pids, pid))?;
    Ok(self.window_menus.menu_of(window, menubars))
  }
}
