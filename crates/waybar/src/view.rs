use niri_global_menu_core::{
  menu::{MenuEntry, MenuItem, MenuRef, Toggle},
  session::ShownMenu,
};
use waybar_cffi::gtk::{self, prelude::*};

use crate::hub::activate;

const STYLE_CLASS: &str = "global-menu";
const SHORTCUT_CLASS: &str = "shortcut";
const SHORTCUT_GAP: i32 = 24;

pub(crate) struct MenuBarView {
  menubar: gtk::MenuBar,
}

impl MenuBarView {
  pub(crate) fn new(container: &gtk::Container) -> Self {
    let menubar = gtk::MenuBar::new();
    menubar.style_context().add_class(STYLE_CLASS);
    container.add(&menubar);
    Self { menubar }
  }

  pub(crate) fn show(&self, menu: Option<&ShownMenu>) {
    self.menubar.foreach(|child| self.menubar.remove(child));
    if let Some(menu) = menu {
      append_items(&self.menubar, &menu.items, &menu.source);
    }
    self.menubar.show_all();
  }
}

fn append_items(shell: &impl IsA<gtk::MenuShell>, items: &[MenuItem], source: &MenuRef) {
  for item in items {
    shell.append(&widget_for(item, source));
  }
}

fn widget_for(item: &MenuItem, source: &MenuRef) -> gtk::MenuItem {
  let MenuItem::Entry(entry) = item else {
    return gtk::SeparatorMenuItem::new().upcast();
  };
  let widget = labelled(entry);
  widget.set_sensitive(entry.enabled);
  if !entry.children.is_empty() {
    widget.set_submenu(Some(&submenu_of(entry, source)));
  } else if let Some(action) = entry.action.clone() {
    let source = source.clone();
    widget.connect_activate(move |_| activate(source.clone(), action.clone()));
  }
  widget
}

fn labelled(entry: &MenuEntry) -> gtk::MenuItem {
  let widget = toggle_or_plain(entry.toggle);
  widget.add(&content_of(entry));
  widget
}

fn toggle_or_plain(toggle: Option<Toggle>) -> gtk::MenuItem {
  let (on, radio) = match toggle {
    None => return gtk::MenuItem::new(),
    Some(Toggle::Check(on)) => (on, false),
    Some(Toggle::Radio(on)) => (on, true),
  };
  let widget = gtk::CheckMenuItem::new();
  widget.set_draw_as_radio(radio);
  widget.set_active(on);
  widget.upcast()
}

fn content_of(entry: &MenuEntry) -> gtk::Box {
  let content = gtk::Box::new(gtk::Orientation::Horizontal, SHORTCUT_GAP);
  let label = gtk::Label::new(Some(&entry.label));
  label.set_xalign(0.0);
  content.pack_start(&label, true, true, 0);
  if let Some(shortcut) = &entry.shortcut {
    let hint = gtk::Label::new(Some(shortcut));
    hint.style_context().add_class(SHORTCUT_CLASS);
    content.pack_end(&hint, false, false, 0);
  }
  content
}

fn submenu_of(entry: &MenuEntry, source: &MenuRef) -> gtk::Menu {
  let submenu = gtk::Menu::new();
  submenu.style_context().add_class(STYLE_CLASS);
  append_items(&submenu, &entry.children, source);
  submenu.show_all();
  submenu
}
