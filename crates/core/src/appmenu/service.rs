use std::{
  sync::{Arc, mpsc},
  thread,
  time::Duration,
};

use zbus::{Connection, connection, fdo};

use super::{
  MenuRegistry,
  departures::forget_departed_services,
  registrar::{OnChange, Registrar},
};
use crate::{Error, Result};

const NAME: &str = "com.canonical.AppMenu.Registrar";
const PATH: &str = "/com/canonical/AppMenu/Registrar";
const METHOD_TIMEOUT: Duration = Duration::from_secs(1);

pub(super) fn spawn_registrar(
  registry: MenuRegistry,
  on_change: impl Fn() + Send + Sync + 'static,
) -> Result<Connection> {
  let on_change: OnChange = Arc::new(on_change);
  let (started_tx, started_rx) = mpsc::sync_channel(1);

  thread::spawn(move || {
    zbus::block_on(async move {
      match start(&registry, &on_change).await {
        Ok((connection, owner_changes)) => {
          let _ = started_tx.send(Ok(connection));
          forget_departed_services(owner_changes, registry, on_change).await;
        }
        Err(error) => {
          let _ = started_tx.send(Err(error));
        }
      }
    });
  });

  Ok(started_rx.recv().map_err(|_| Error::RegistrarStopped)??)
}

async fn start(
  registry: &MenuRegistry,
  on_change: &OnChange,
) -> zbus::Result<(Connection, fdo::NameOwnerChangedStream)> {
  let registrar = Registrar::new(registry.clone(), on_change.clone());
  let connection = connection::Builder::session()
    .name(NAME)
    .allow_name_replacements(false)
    .replace_existing_names(false)
    .method_timeout(METHOD_TIMEOUT)
    .serve_at(PATH, registrar)
    .build()
    .await?;
  let owner_changes = fdo::DBusProxy::new(&connection)
    .await?
    .receive_name_owner_changed()
    .await?;
  Ok((connection, owner_changes))
}
