use std::collections::VecDeque;

use zbus::{Connection, fdo, names::UniqueName};
use zbus_xml::Node;

const ROOT: &str = "/";
const MAX_OBJECTS: usize = 256;

pub(super) struct ExportedObject {
  pub(super) path: String,
  node: Node<'static>,
}

impl ExportedObject {
  pub(super) fn implements(&self, interface: &str) -> bool {
    self
      .node
      .interfaces()
      .iter()
      .any(|implemented| implemented.name().as_str() == interface)
  }
}

pub(super) async fn exported_objects(connection: &Connection, service: &UniqueName<'_>) -> Vec<ExportedObject> {
  let mut objects = Vec::new();
  let mut pending = VecDeque::from([ROOT.to_owned()]);
  while objects.len() < MAX_OBJECTS {
    let Some(path) = pending.pop_front() else { break };
    // An object that does not answer ends the walk, so an unresponsive
    // application costs one method timeout rather than one per object.
    let Some(node) = introspect(connection, service, &path).await else {
      break;
    };
    let children = node.nodes().iter().filter_map(Node::name).take(MAX_OBJECTS);
    pending.extend(children.map(|child| child_path(&path, child)));
    objects.push(ExportedObject { path, node });
  }
  objects
}

fn child_path(parent: &str, child: &str) -> String {
  if parent == ROOT {
    format!("{ROOT}{child}")
  } else {
    format!("{parent}/{child}")
  }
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
