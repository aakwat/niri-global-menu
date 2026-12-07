use niri_ipc::Window;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusedWindow {
  pub id: u64,
  pub app_id: Option<String>,
  pub pid: Option<u32>,
  /// Every window of the same process, this one included, oldest first.
  pub(crate) process_windows: Vec<u64>,
}

impl FocusedWindow {
  pub(super) fn among<'a>(focused: &Window, windows: impl Iterator<Item = &'a Window>) -> Self {
    let mut process_windows: Vec<u64> = windows
      .filter(|window| window.pid == focused.pid)
      .map(|window| window.id)
      .collect();
    process_windows.sort_unstable();
    Self {
      id: focused.id,
      app_id: focused.app_id.clone(),
      pid: focused.pid.and_then(|pid| u32::try_from(pid).ok()),
      process_windows,
    }
  }
}
