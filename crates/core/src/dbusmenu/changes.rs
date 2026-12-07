use std::thread;

use zbus::{Connection, MatchRule, MessageStream, export::ordered_stream::OrderedStreamExt, message};

use super::proxy::INTERFACE;
use crate::{
  Result,
  appmenu::{MenuRef, Protocol},
};

pub fn forward_menu_changes(connection: &Connection, on_change: impl Fn(MenuRef) + Send + 'static) -> Result<()> {
  let mut signals = zbus::block_on(subscribe(connection))?;
  thread::spawn(move || {
    zbus::block_on(async move {
      while let Some(Ok(signal)) = signals.next().await {
        if let Some(menu) = origin_of(&signal) {
          on_change(menu);
        }
      }
    });
  });
  Ok(())
}

async fn subscribe(connection: &Connection) -> zbus::Result<MessageStream> {
  let rule = MatchRule::builder()
    .msg_type(message::Type::Signal)
    .interface(INTERFACE)
    .build()?;
  MessageStream::for_match_rule(rule, connection, None).await
}

fn origin_of(signal: &zbus::Message) -> Option<MenuRef> {
  let header = signal.header();
  Some(MenuRef {
    service: header.sender()?.to_owned().into(),
    path: header.path()?.to_owned().into(),
    protocol: Protocol::DBusMenu,
  })
}
