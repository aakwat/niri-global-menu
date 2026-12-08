mod changes;
mod item;
mod label;
mod protocol;
mod separators;
mod shortcut;

pub(crate) use changes::{ChangeOrigin, forward_menu_changes};
pub use item::{ActionTarget, ItemAction, MenuEntry, MenuItem, Toggle};
pub(crate) use label::sanitize_label;
pub(crate) use protocol::{activate, prime_menu, read_menu};
pub(crate) use shortcut::shortcut_text;

pub use crate::appmenu::MenuRef;
