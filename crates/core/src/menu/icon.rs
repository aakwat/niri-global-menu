const MAX_LENGTH: usize = 128;
const MAX_NAMES: usize = 8;

// The names come from another process and end up in an icon theme lookup, so
// only plain theme names pass: no paths and nothing a loader could interpret.
pub(crate) fn icon_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
  names
    .into_iter()
    .filter(|name| is_theme_name(name))
    .take(MAX_NAMES)
    .map(str::to_owned)
    .collect()
}

fn is_theme_name(name: &str) -> bool {
  !name.is_empty()
    && name.len() <= MAX_LENGTH
    && name
      .bytes()
      .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod tests {
  use super::icon_names;

  #[test]
  fn keeps_theme_names_in_order_and_drops_paths() {
    let long = "a".repeat(129);
    let offered = ["no-such-icon", "/usr/share/icons/x.png", "edit-cut", "../x", "", &long];
    assert_eq!(icon_names(offered), ["no-such-icon", "edit-cut"]);
  }

  #[test]
  fn keeps_a_bounded_number_of_names() {
    assert_eq!(icon_names(["edit-cut"; 20]).len(), 8);
  }
}
