#![forbid(unsafe_code)]

mod appmenu;
mod dbusmenu;
mod error;
mod gtkmenu;
pub mod menu;
mod niri;
pub mod session;

pub use error::{Error, Result};
