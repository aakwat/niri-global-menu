const MAX_LENGTH: usize = 128;

// The name comes from another process and ends up in an icon theme lookup, so
// only plain theme names pass: no paths and nothing a loader could interpret.
pub(crate) fn icon_name(name: &str) -> Option<String> {
  let plain = !name.is_empty()
    && name.len() <= MAX_LENGTH
    && name
      .bytes()
      .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
  plain.then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
  use super::icon_name;

  #[test]
  fn accepts_theme_names_and_rejects_paths() {
    assert_eq!(icon_name("edit-undo").as_deref(), Some("edit-undo"));
    assert_eq!(
      icon_name("document-save-symbolic").as_deref(),
      Some("document-save-symbolic")
    );
    assert_eq!(icon_name("/usr/share/icons/x.png"), None);
    assert_eq!(icon_name("../x"), None);
    assert_eq!(icon_name(""), None);
    assert_eq!(icon_name(&"a".repeat(129)), None);
  }
}
