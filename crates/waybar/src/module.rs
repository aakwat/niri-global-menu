use serde::Deserialize;
use waybar_cffi::{InitInfo, Module, gtk::glib};

use crate::{hub::subscribe, view::MenuBarView};

pub(crate) struct GlobalMenu {
  rendering: glib::JoinHandle<()>,
}

#[derive(Deserialize)]
pub(crate) struct Config {}

impl Module for GlobalMenu {
  type Config = Config;

  fn init(info: &InitInfo, _config: Config) -> Self {
    let view = MenuBarView::new(&info.get_root_widget());
    let menus = subscribe();

    let rendering = glib::MainContext::default().spawn_local(async move {
      while let Ok(menu) = menus.recv().await {
        view.show(menu.as_ref());
      }
      view.show(None);
    });

    Self { rendering }
  }
}

impl Drop for GlobalMenu {
  fn drop(&mut self) {
    self.rendering.abort();
  }
}
