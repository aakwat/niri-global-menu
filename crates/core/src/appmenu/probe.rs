use zbus::{
  Connection, OwnedObjectPath, fdo,
  names::{BusName, UniqueName},
};
use zbus_xml::Node;

use super::MenuRef;

const MENUBAR_PARENT: &str = "/MenuBar";
const DBUSMENU: &str = "com.canonical.dbusmenu";

pub(super) async fn find_menubar(connection: &Connection, pid: u32) -> zbus::Result<Option<MenuRef>> {
  let bus = fdo::DBusProxy::new(connection).await?;
  let mut menubars = Vec::new();
  for name in bus.list_names().await? {
    let BusName::Unique(service) = name.inner() else {
      continue;
    };
    if bus.get_connection_unix_process_id(name.inner().clone()).await.ok() == Some(pid) {
      menubars.extend(menubars_of(connection, service).await);
    }
  }
  Ok(if menubars.len() == 1 { menubars.pop() } else { None })
}

async fn menubars_of(connection: &Connection, service: &UniqueName<'_>) -> Vec<MenuRef> {
  let Some(parent) = introspect(connection, service, MENUBAR_PARENT).await else {
    return Vec::new();
  };
  let mut menubars = Vec::new();
  // Qt exports a window's menubar at /MenuBar/<n>. /MenuBar itself is a tray
  // icon's menu and must never be shown as the application menu.
  for child in parent.nodes().iter().filter_map(Node::name) {
    let path = format!("{MENUBAR_PARENT}/{child}");
    let Some(node) = introspect(connection, service, &path).await else {
      continue;
    };
    let is_menu = node
      .interfaces()
      .iter()
      .any(|interface| interface.name().as_str() == DBUSMENU);
    if let (true, Ok(path)) = (is_menu, OwnedObjectPath::try_from(path)) {
      menubars.push(MenuRef {
        service: service.to_owned().into(),
        path,
      });
    }
  }
  menubars
}

async fn introspect(connection: &Connection, service: &UniqueName<'_>, path: &str) -> Option<Node<'static>> {
  let proxy = fdo::IntrospectableProxy::builder(connection)
    .destination(service.to_owned())
    .path(path.to_owned())
    .build()
    .await
    .ok()?;
  let xml = proxy.introspect().await.ok()?;
  Node::from_reader(xml.as_bytes()).ok()
}
