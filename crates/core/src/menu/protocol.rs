use zbus::Connection;

use super::{ItemAction, MenuItem, separators::without_stray_separators};
use crate::{
  Error, Result,
  appmenu::{MenuRef, Protocol},
  dbusmenu, gtkmenu,
};

pub(crate) fn read_menu(connection: &Connection, menu: &MenuRef) -> Result<Vec<MenuItem>> {
  let items = match &menu.protocol {
    Protocol::DBusMenu => dbusmenu::read_menu(connection, menu),
    Protocol::GtkMenus { actions } => gtkmenu::read_menu(connection, menu, actions),
  }?;
  Ok(without_stray_separators(items))
}

pub(crate) fn prime_menu(connection: &Connection, menu: &MenuRef) -> Result<()> {
  match &menu.protocol {
    Protocol::DBusMenu => dbusmenu::prime_menu(connection, menu),
    Protocol::GtkMenus { actions } => gtkmenu::prime_menu(connection, menu, actions),
  }
}

pub(crate) fn activate(connection: &Connection, menu: &MenuRef, action: &ItemAction) -> Result<()> {
  match (&menu.protocol, action) {
    (Protocol::DBusMenu, ItemAction::DBusMenu { id }) => dbusmenu::activate(connection, menu, *id),
    (Protocol::GtkMenus { actions }, ItemAction::Gtk { name, target }) => {
      gtkmenu::activate(connection, &menu.service, actions, name, target.as_ref())
    }
    _ => Err(Error::ForeignAction),
  }
}
