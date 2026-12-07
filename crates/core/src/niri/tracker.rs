use niri_ipc::{
  Event,
  state::{EventStreamStatePart, WindowsState},
};

use super::FocusedWindow;

#[derive(Default)]
pub(super) struct FocusTracker {
  windows: WindowsState,
  focused: Option<FocusedWindow>,
}

impl FocusTracker {
  pub(super) fn focused(&self) -> Option<&FocusedWindow> {
    self.focused.as_ref()
  }

  /// Returns whether the event changed the focused window.
  pub(super) fn apply(&mut self, event: Event) -> bool {
    self.windows.apply(event);
    let windows = &self.windows.windows;
    let focused = windows
      .values()
      .find(|window| window.is_focused)
      .map(|focused| FocusedWindow::among(focused, windows.values()));
    let changed = focused != self.focused;
    self.focused = focused;
    changed
  }
}
