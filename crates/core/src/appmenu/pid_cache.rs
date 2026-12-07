use std::collections::HashMap;

use zbus::{
  fdo,
  names::{BusName, OwnedUniqueName},
};

#[derive(Default)]
pub(super) struct PidCache {
  pids: HashMap<OwnedUniqueName, u32>,
}

impl PidCache {
  pub(super) async fn services_of(&mut self, bus: &fdo::DBusProxy<'_>, pid: u32) -> zbus::Result<Vec<OwnedUniqueName>> {
    self.pids = self.pids_of_live_connections(bus).await?;
    Ok(
      self
        .pids
        .iter()
        .filter(|(_, owner)| **owner == pid)
        .map(|(service, _)| service.clone())
        .collect(),
    )
  }

  async fn pids_of_live_connections(&self, bus: &fdo::DBusProxy<'_>) -> zbus::Result<HashMap<OwnedUniqueName, u32>> {
    let mut live = HashMap::new();
    for name in bus.list_names().await? {
      let BusName::Unique(service) = name.inner() else {
        continue;
      };
      let service = OwnedUniqueName::from(service.to_owned());
      let owner = match self.pids.get(&service) {
        Some(known) => Some(*known),
        None => bus.get_connection_unix_process_id(name.inner().clone()).await.ok(),
      };
      if let Some(owner) = owner {
        live.insert(service, owner);
      }
    }
    Ok(live)
  }
}
