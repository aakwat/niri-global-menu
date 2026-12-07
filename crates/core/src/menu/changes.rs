use std::{sync::Arc, thread};

use zbus::{
  Connection, MatchRule, Message, MessageStream, OwnedObjectPath, export::ordered_stream::OrderedStreamExt, message,
  names::OwnedUniqueName,
};

use crate::{
  Result,
  appmenu::{MenuRef, Protocol},
  dbusmenu, gtkmenu,
};

const CHANGE_INTERFACES: [&str; 2] = [dbusmenu::INTERFACE, gtkmenu::ACTIONS_INTERFACE];

pub(crate) struct ChangeOrigin {
  service: OwnedUniqueName,
  path: OwnedObjectPath,
}

impl ChangeOrigin {
  pub(crate) fn concerns(&self, menu: &MenuRef) -> bool {
    let signalling_path = match &menu.protocol {
      Protocol::DBusMenu => &menu.path,
      Protocol::GtkMenus { actions } => actions,
    };
    self.service == menu.service && self.path == *signalling_path
  }

  fn of(signal: &Message) -> Option<Self> {
    let header = signal.header();
    Some(Self {
      service: header.sender()?.to_owned().into(),
      path: header.path()?.to_owned().into(),
    })
  }
}

pub(crate) fn forward_menu_changes(
  connection: &Connection,
  on_change: impl Fn(ChangeOrigin) + Send + Sync + 'static,
) -> Result<()> {
  let on_change = Arc::new(on_change);
  for interface in CHANGE_INTERFACES {
    let signals = zbus::block_on(subscribe(connection, interface))?;
    let on_change = on_change.clone();
    thread::spawn(move || zbus::block_on(forward(signals, &*on_change)));
  }
  Ok(())
}

async fn subscribe(connection: &Connection, interface: &str) -> zbus::Result<MessageStream> {
  let rule = MatchRule::builder()
    .msg_type(message::Type::Signal)
    .interface(interface)
    .build()?;
  MessageStream::for_match_rule(rule, connection, None).await
}

async fn forward(mut signals: MessageStream, on_change: &impl Fn(ChangeOrigin)) {
  while let Some(Ok(signal)) = signals.next().await {
    if let Some(origin) = ChangeOrigin::of(&signal) {
      on_change(origin);
    }
  }
}
