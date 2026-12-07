#![forbid(unsafe_code)]

pub mod appmenu;
pub mod dbusmenu;
mod error;
pub mod niri;
pub mod session;

pub use error::{Error, Result};
