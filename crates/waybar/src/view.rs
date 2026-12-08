use niri_global_menu_core::{
  menu::{MenuEntry, MenuItem, MenuRef, Toggle},
  session::ShownMenu,
};
use waybar_cffi::gtk::{self, prelude::*};

use crate::hub::activate;

const STYLE_CLASS: &str = "global-menu";
const SHORTCUT_CLASS: &str = "shortcut";
const SHORTCUT_GAP: i32 = 24;
const ICON_SIZE: i32 = 16;
const ICON_GAP: i32 = 8;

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
      append_items(&self.menubar, &menu.items, &menu.source, false);
    }
    self.menubar.show_all();
  }
}

fn append_items(shell: &impl IsA<gtk::MenuShell>, items: &[MenuItem], source: &MenuRef, icon_column: bool) {
  for item in items {
    shell.append(&widget_for(item, source, icon_column));
  }
}

fn widget_for(item: &MenuItem, source: &MenuRef, icon_column: bool) -> gtk::MenuItem {
  let MenuItem::Entry(entry) = item else {
    return gtk::SeparatorMenuItem::new().upcast();
  };
  let widget = labelled(entry, icon_column);
  widget.set_sensitive(entry.enabled);
  if !entry.children.is_empty() {
    widget.set_submenu(Some(&submenu_of(entry, source)));
  } else if let Some(action) = entry.action.clone() {
    let source = source.clone();
    widget.connect_activate(move |_| activate(source.clone(), action.clone()));
  }
  widget
}

fn labelled(entry: &MenuEntry, icon_column: bool) -> gtk::MenuItem {
  let widget = toggle_or_plain(entry.toggle);
  widget.add(&content_of(entry, icon_column));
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

fn content_of(entry: &MenuEntry, icon_column: bool) -> gtk::Box {
  let content = gtk::Box::new(gtk::Orientation::Horizontal, ICON_GAP);
  if icon_column {
    content.pack_start(&icon_of(entry), false, false, 0);
  }
  let label = gtk::Label::new(Some(&entry.label));
  label.set_xalign(0.0);
  content.pack_start(&label, true, true, 0);
  if let Some(shortcut) = &entry.shortcut {
    let hint = gtk::Label::new(Some(shortcut));
    hint.style_context().add_class(SHORTCUT_CLASS);
    hint.set_margin_start(SHORTCUT_GAP - ICON_GAP);
    content.pack_end(&hint, false, false, 0);
  }
  content
}

// Stays empty but keeps its size for an entry without an icon, so the labels
// of a menu line up.
fn icon_of(entry: &MenuEntry) -> gtk::Image {
  let icon = gtk::Image::new();
  if let Some(name) = themed_icon(entry) {
    icon.set_from_icon_name(Some(name), gtk::IconSize::Menu);
  }
  icon.set_pixel_size(ICON_SIZE);
  icon.set_size_request(ICON_SIZE, ICON_SIZE);
  icon
}

// GTK draws a "missing image" picture for a name the theme does not have.
fn themed_icon(entry: &MenuEntry) -> Option<&str> {
  let theme = gtk::IconTheme::default()?;
  entry.icons.iter().map(String::as_str).find(|name| theme.has_icon(name))
}

fn has_toggle(item: &MenuItem) -> bool {
  matches!(item, MenuItem::Entry(entry) if entry.toggle.is_some())
}

fn has_icon(item: &MenuItem) -> bool {
  matches!(item, MenuItem::Entry(entry) if themed_icon(entry).is_some())
}

fn submenu_of(entry: &MenuEntry, source: &MenuRef) -> gtk::Menu {
  let submenu = gtk::Menu::new();
  submenu.style_context().add_class(STYLE_CLASS);
  // GTK otherwise keeps an empty column for toggle marks in every menu.
  submenu.set_reserve_toggle_size(entry.children.iter().any(has_toggle));
  let icon_column = entry.children.iter().any(has_icon);
  append_items(&submenu, &entry.children, source, icon_column);
  submenu.show_all();
  submenu
}
