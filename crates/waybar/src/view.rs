use niri_global_menu_core::{
  dbusmenu::{MenuEntry, MenuItem},
  session::ShownMenu,
};
use waybar_cffi::gtk::{self, prelude::*};

const STYLE_CLASS: &str = "global-menu";

pub struct MenuBarView {
  menubar: gtk::MenuBar,
}

impl MenuBarView {
  pub fn new(container: &gtk::Container) -> Self {
    let menubar = gtk::MenuBar::new();
    menubar.style_context().add_class(STYLE_CLASS);
    container.add(&menubar);
    Self { menubar }
  }

  pub fn show(&self, menu: Option<&ShownMenu>) {
    self.menubar.foreach(|child| self.menubar.remove(child));
    for entry in menu.into_iter().flat_map(|menu| &menu.items).filter_map(as_entry) {
      let item = gtk::MenuItem::with_label(&entry.label);
      item.set_sensitive(entry.enabled);
      self.menubar.append(&item);
    }
    self.menubar.show_all();
  }
}

fn as_entry(item: &MenuItem) -> Option<&MenuEntry> {
  match item {
    MenuItem::Entry(entry) => Some(entry),
    MenuItem::Separator => None,
  }
}
