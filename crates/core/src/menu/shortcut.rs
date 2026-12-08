// The order here is the order the glyphs are shown in.
const MODIFIERS: [(&str, &str); 4] = [("Alt", "⌥"), ("Shift", "⇧"), ("Control", "⌃"), ("Super", "⌘")];

pub(crate) fn shortcut_text<'a>(keys: impl IntoIterator<Item = &'a str>) -> Option<String> {
  let keys: Vec<&str> = keys.into_iter().map(canonical).collect();
  if keys.is_empty() {
    return None;
  }
  let mut text: String = MODIFIERS
    .iter()
    .filter(|(name, _)| keys.contains(name))
    .map(|(_, glyph)| *glyph)
    .collect();
  for key in keys.iter().filter(|key| !is_modifier(key)) {
    text.push_str(&key_name(key));
  }
  Some(text)
}

// GTK names the platform's main modifier "Primary"; on Linux that is Control.
fn canonical(key: &str) -> &str {
  if key == "Primary" { "Control" } else { key }
}

fn is_modifier(key: &str) -> bool {
  MODIFIERS.iter().any(|(name, _)| *name == key)
}

fn key_name(key: &str) -> String {
  let glyph = match key {
    "Return" | "KP_Enter" => "↩",
    "BackSpace" => "⌫",
    "Delete" => "⌦",
    "Escape" => "⎋",
    "Tab" => "⇥",
    "Up" => "↑",
    "Down" => "↓",
    "Left" => "←",
    "Right" => "→",
    "plus" => "+",
    "minus" => "-",
    "comma" => ",",
    "period" => ".",
    "space" => "Space",
    letter if letter.chars().count() == 1 => return letter.to_uppercase(),
    named => named,
  };
  glyph.to_owned()
}

#[cfg(test)]
mod tests {
  use super::shortcut_text;

  #[test]
  fn shows_modifier_glyphs_in_a_fixed_order_before_the_key() {
    assert_eq!(shortcut_text(["Control", "z"]).as_deref(), Some("⌃Z"));
    assert_eq!(shortcut_text(["Control", "Shift", "z"]).as_deref(), Some("⇧⌃Z"));
    assert_eq!(shortcut_text(["Shift", "Primary", "z"]).as_deref(), Some("⇧⌃Z"));
    assert_eq!(shortcut_text(["Alt", "F4"]).as_deref(), Some("⌥F4"));
    assert_eq!(shortcut_text(["Super", "Return"]).as_deref(), Some("⌘↩"));
    assert_eq!(shortcut_text([]), None);
  }
}
