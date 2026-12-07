use zbus::{Connection, Variant};

use super::proxy::connect;
use crate::{Result, appmenu::MenuRef};

const CLICKED: &str = "clicked";

pub(crate) fn activate(connection: &Connection, menu: &MenuRef, item_id: i32) -> Result<()> {
  Ok(zbus::block_on(send_click(connection, menu, item_id))?)
}

async fn send_click(connection: &Connection, menu: &MenuRef, item_id: i32) -> zbus::Result<()> {
  let no_data = Variant::I32(0);
  let no_timestamp = 0;
  connect(connection, menu)
    .await?
    .event(item_id, CLICKED, &no_data, no_timestamp)
    .await
}
