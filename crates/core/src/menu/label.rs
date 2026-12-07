const MAX_LABEL_CHARS: usize = 128;

pub(crate) fn sanitize_label(untrusted: &str) -> String {
  let printable: String = untrusted.chars().filter(|character| !character.is_control()).collect();
  strip_mnemonics(&printable).chars().take(MAX_LABEL_CHARS).collect()
}

fn strip_mnemonics(label: &str) -> String {
  label.replace("__", "\0").replace('_', "").replace('\0', "_")
}
