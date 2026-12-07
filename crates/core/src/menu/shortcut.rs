const SEPARATOR: &str = "+";

pub(crate) fn shortcut_text<'a>(keys: impl IntoIterator<Item = &'a str>) -> Option<String> {
  let names: Vec<String> = keys.into_iter().map(display_name).collect();
  (!names.is_empty()).then(|| names.join(SEPARATOR))
}

fn display_name(key: &str) -> String {
  match key {
    "Control" | "Primary" => "Ctrl".to_owned(),
    letter if letter.chars().count() == 1 => letter.to_uppercase(),
    named => named.to_owned(),
  }
}

#[cfg(test)]
mod tests {
  use super::shortcut_text;

  #[test]
  fn joins_keys_with_display_names() {
    assert_eq!(
      shortcut_text(["Control", "Shift", "s"]).as_deref(),
      Some("Ctrl+Shift+S")
    );
    assert_eq!(shortcut_text(["Primary", "F5"]).as_deref(), Some("Ctrl+F5"));
    assert_eq!(shortcut_text([]), None);
  }
}
