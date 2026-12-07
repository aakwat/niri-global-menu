#![forbid(unsafe_code)]

pub mod appmenu;
mod dbusmenu;
mod error;
mod gtkmenu;
pub mod menu;
pub mod niri;
pub mod session;

pub use error::{Error, Result};
