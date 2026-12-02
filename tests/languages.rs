//! Every language shipped holds exactly the messages English has, with the same placeholders.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The fewest languages a package may hold beside English.
const LEAST: usize = 16;

/// The names a message fills in, such as `$n`: every one English uses, a translation must use, and no others. How many
/// plural lines a language has is its own business.
fn placeholders(value: &str) -> Vec<String> {
    let mut found: Vec<String> = value.split('$').skip(1)
        .map(|rest| rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect::<String>())
        .filter(|name| !name.is_empty()).collect();
    found.sort();
    found.dedup();
    found
}

fn messages(file: &Path) -> BTreeMap<String, Vec<String>> {
    let text = fs::read_to_string(file).unwrap_or_default();
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut last = None;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        if line.starts_with(|c: char| c.is_ascii_lowercase()) {
            if let Some((key, value)) = line.split_once('=') {
                last = Some(key.trim().to_string());
                out.insert(key.trim().to_string(), value.to_string());
                continue;
            }
        }
        if let (Some(key), true) = (&last, line.starts_with(' ')) {
            out.entry(key.clone()).or_default().push_str(line);
        }
    }
    out.into_iter().map(|(k, v)| (k, placeholders(&v))).collect()
}

#[test]
fn every_language_has_the_messages_english_has_and_no_others() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang");
    let english = root.join("en");
    let mut whole = 0;
    for lang in fs::read_dir(&root).unwrap().flatten().map(|e| e.path()).filter(|p| p != &english) {
        let name = lang.file_name().unwrap().to_string_lossy().to_string();
        for file in fs::read_dir(&english).unwrap().flatten().map(|e| e.file_name()) {
            let (want, have) = (messages(&english.join(&file)), messages(&lang.join(&file)));
            assert!(!want.is_empty(), "{file:?} has messages");
            assert_eq!(want, have, "{name} {file:?}");
        }
        whole += 1;
    }
    assert!(whole >= LEAST, "{whole} languages");
}
