use niri_ipc::Window;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusedWindow {
  pub id: u64,
  pub app_id: Option<String>,
  pub pid: Option<u32>,
}

impl From<&Window> for FocusedWindow {
  fn from(window: &Window) -> Self {
    Self {
      id: window.id,
      app_id: window.app_id.clone(),
      pid: window.pid.and_then(|pid| u32::try_from(pid).ok()),
    }
  }
}
