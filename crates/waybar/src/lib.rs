mod hub;
mod module;
mod view;

use waybar_cffi::{Module, waybar_module};

use crate::module::GlobalMenu;

waybar_module!(GlobalMenu);
