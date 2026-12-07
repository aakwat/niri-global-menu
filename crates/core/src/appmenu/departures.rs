use zbus::{export::ordered_stream::OrderedStreamExt, fdo::NameOwnerChangedStream};

use super::{MenuRegistry, registrar::OnChange};

pub(super) async fn forget_departed_services(
  mut owner_changes: NameOwnerChangedStream,
  registry: MenuRegistry,
  on_change: OnChange,
) {
  while let Some(change) = owner_changes.next().await {
    let Ok(args) = change.args() else { continue };
    if args.new_owner().is_none() && registry.forget_service(args.name().as_str()) {
      on_change();
    }
  }
}
