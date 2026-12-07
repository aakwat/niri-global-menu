use std::sync::Arc;

use zbus::{Connection, OwnedObjectPath, fdo, interface, message::Header, names::UniqueName};

use super::{MenuRef, MenuRegistry, Protocol};

pub(super) type OnChange = Arc<dyn Fn() + Send + Sync>;

pub(super) struct Registrar {
  registry: MenuRegistry,
  on_change: OnChange,
}

impl Registrar {
  pub(super) fn new(registry: MenuRegistry, on_change: OnChange) -> Self {
    Self { registry, on_change }
  }
}

#[interface(name = "com.canonical.AppMenu.Registrar")]
impl Registrar {
  async fn register_window(
    &self,
    window_id: u32,
    menu_object_path: OwnedObjectPath,
    #[zbus(header)] header: Header<'_>,
    #[zbus(connection)] connection: &Connection,
  ) -> fdo::Result<()> {
    let service = sender(&header)?;
    // The pid comes from the bus daemon, never from the caller, so a process
    // can only register a menu for itself.
    let pid = fdo::DBusProxy::new(connection)
      .await?
      .get_connection_unix_process_id(service.clone().into())
      .await?;
    let menu = MenuRef {
      service: service.into(),
      path: menu_object_path,
      protocol: Protocol::DBusMenu,
    };
    self.registry.register(pid, window_id, menu);
    (self.on_change)();
    Ok(())
  }

  fn unregister_window(&self, window_id: u32, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
    if self.registry.unregister(sender(&header)?.as_str(), window_id) {
      (self.on_change)();
    }
    Ok(())
  }
}

fn sender(header: &Header<'_>) -> fdo::Result<UniqueName<'static>> {
  header
    .sender()
    .map(UniqueName::to_owned)
    .ok_or_else(|| fdo::Error::Failed("the message has no sender".to_owned()))
}
