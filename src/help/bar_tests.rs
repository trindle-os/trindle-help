//! The pages and the window's words for the desktop that is chosen: the ring or the bar, never the name of the other, and never "bottom bar".

use super::pages::{self, bar_chosen, choose, Doc, Kind};
use super::*;

/// The pictures that show the ring, which the bar's pages never show.
const RING_PICTURES: [&str; 6] = ["ring.png", "ring-layout.svg", "ring-wifi.png", "ring-notes.png", "welcome.png", "settings.png"];

/// Words before "bar" that make it something else than the bar.
const OTHER_BARS: [&str; 6] = ["side", "title", "top", "progress", "search", "find"];

/// What the bar's pages may say with "ring" in it, and why.
const RING_STAYS: [(&str, &str); 6] = [
    ("[Ring]", "the name of a section of a plugin's file, which is the same on either desktop"),
    ("a ring that fills up", "a progress ring on Folders' copy card, drawn by Folders"),
    ("The ring round the button shows progress", "a progress ring on Apps' own buttons, not the desktop"),
    ("Two rings below show", "the two usage rings of the Drives window, drawn by Drives"),
    ("opens as the ring or the bar", "the choice itself, which names both"),
    ("the ring ends with", "the same progress ring, ending in the words Not done"),
];

fn sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("site/content");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir).unwrap().flatten()
        .filter_map(|e| Some((e.file_name().into_string().ok()?.strip_suffix(".md")?.to_string(), std::fs::read_to_string(e.path()).ok()?)))
        .collect();
    out.sort();
    out
}

/// The words of a text, the addresses inside links left out: `ring.html` is a page's name, not the desktop.
fn words(text: &str) -> Vec<String> {
    let mut plain = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        plain.push_str(&rest[..at]);
        rest = &rest[at + 2..];
        rest = &rest[rest.find([' ', ')']).unwrap_or(rest.len())..];
    }
    plain.push_str(rest);
    plain.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

#[test]
fn only_a_bar_setting_of_bar_is_the_bar() {
    assert!(bar_chosen("bar"));
    for other in ["", "ring", "Bar", "bar ", "bottom", "yes"] {
        assert!(!bar_chosen(other), "{other:?}");
    }
}

#[test]
fn a_page_is_read_with_the_words_of_the_desktop_chosen() {
    let text = "all one\n<!-- ring -->\nring words\n<!-- bar -->\nbar words\n<!-- both -->\nall two\n";
    assert_eq!(choose(text, false), "all one\nring words\nall two\n");
    assert_eq!(choose(text, true), "all one\nbar words\nall two\n");
    assert_eq!(choose("a\n<!-- bar -->\nonly bar\n<!-- both -->\nb\n", false), "a\nb\n");
    assert_eq!(choose("a\n<!-- ring -->\nonly ring\n<!-- both -->\nb\n", true), "a\nb\n");
}

#[test]
fn every_page_marks_the_two_desktops_in_order_and_closes_what_it_opens() {
    for (id, text) in sources() {
        let mut open = "both";
        for (n, line) in text.lines().enumerate() {
            let next = match line.trim() {
                "<!-- ring -->" => "ring",
                "<!-- bar -->" => "bar",
                "<!-- both -->" => "both",
                _ => continue,
            };
            let ok = matches!((open, next), ("both", "ring" | "bar") | ("ring", "bar") | ("bar" | "ring", "both"));
            assert!(ok, "{id} line {}: {next} after {open}", n + 1);
            open = next;
        }
        assert_eq!(open, "both", "{id} ends inside a part for one desktop");
    }
}

#[test]
fn with_the_ring_no_page_says_bar_except_for_other_bars() {
    let mut found = Vec::new();
    for (id, text) in sources() {
        let w = words(&choose(&text, false));
        for (n, word) in w.iter().enumerate().filter(|(_, w)| *w == "bar" || *w == "bars") {
            let before = n.checked_sub(1).map(|b| w[b].as_str()).unwrap_or("");
            if !OTHER_BARS.contains(&before) {
                found.push(format!("{id}: \"{before} {word}\""));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn nothing_shown_says_bottom_bar_with_either_desktop() {
    let ftl = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang/en/help.ftl")).unwrap();
    let mut shown = vec![("help.ftl".to_string(), ftl)];
    for (id, text) in sources() {
        shown.push((format!("{id} with the ring"), choose(&text, false)));
        shown.push((format!("{id} with the bar"), choose(&text, true)));
    }
    let found: Vec<&str> = shown.iter().filter(|(_, t)| t.to_lowercase().replace('-', " ").contains("bottom bar")).map(|(n, _)| n.as_str()).collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn with_the_bar_no_page_says_ring_except_what_is_not_the_desktop() {
    let mut found = Vec::new();
    for (id, text) in sources() {
        for line in choose(&text, true).lines() {
            let mut left = line.to_string();
            for (said, _why) in RING_STAYS {
                left = left.replace(said, "");
            }
            if words(&left).iter().any(|w| w == "ring" || w == "rings") {
                found.push(format!("{id}: {}", line.chars().take(90).collect::<String>()));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_words_that_stay_on_the_list_are_still_in_the_pages() {
    let all: String = sources().iter().map(|(_, t)| choose(t, true)).collect();
    for (said, why) in RING_STAYS {
        assert!(all.contains(said), "{said:?} ({why}) is no longer written");
    }
}

#[test]
fn the_windows_own_words_name_neither_desktop() {
    let ftl = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang/en/help.ftl")).unwrap();
    let w = words(&ftl.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>().join("\n"));
    assert!(!w.iter().any(|w| w == "ring" || w == "rings" || w == "bar" || w == "bars"));
}

fn both() -> (Vec<Doc>, Vec<Doc>) {
    (pages::all(false), pages::all(true))
}

#[test]
fn both_desktops_have_the_same_pages_and_every_link_and_picture_holds() {
    let (ring, bar) = both();
    let ids = |d: &[Doc]| d.iter().map(|d| d.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&ring), ids(&bar));
    for docs in [&ring, &bar] {
        for d in docs {
            let seen: Vec<&str> = d.parts.iter().map(|p| p.id.as_str()).collect();
            let mut unique = seen.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(seen.len(), unique.len(), "{} repeats an address", d.id);
            for b in d.parts.iter().flat_map(|p| p.blocks.iter().chain(&p.expert)) {
                for l in &b.links {
                    let page = docs.iter().find(|x| x.id == l.page).unwrap_or_else(|| panic!("{} links to {}", d.id, l.page));
                    if let Some(s) = &l.section {
                        assert!(page.parts.iter().any(|p| &p.id == s), "{} links to {}#{s}", d.id, l.page);
                    }
                }
            }
        }
    }
    for d in &bar {
        for b in d.parts.iter().flat_map(|p| p.blocks.iter().chain(&p.expert)).filter(|b| b.kind == Kind::Picture) {
            assert!(!RING_PICTURES.contains(&b.picture.as_str()), "{} shows {} with the bar", d.id, b.picture);
        }
    }
}

#[test]
fn the_ring_page_becomes_the_bar_page_at_the_same_address() {
    let (ring, bar) = both();
    let (r, b) = (ring.iter().find(|d| d.id == "ring").unwrap(), bar.iter().find(|d| d.id == "ring").unwrap());
    assert_eq!((r.title.as_str(), b.title.as_str()), ("The ring", "The bar"));
    assert!(r.parts.iter().any(|p| p.id == "opening-the-ring"));
    assert!(b.parts.iter().any(|p| p.id == "opening-the-menu") && !b.parts.iter().any(|p| p.id == "opening-the-ring"));
}

#[test]
fn a_change_of_desktop_keeps_the_place_when_it_is_in_both_and_goes_to_the_top_when_it_is_not() {
    let mut app = Helper::new(pages::all(false), "ring#opening-the-ring", "");
    app.update(Msg::Go("getting-started".into(), Some("requirements".into())));
    assert!(app.docs.iter().any(|d| d.id == "ring"));
    app.restyle(true);
    let at = |app: &Helper| (app.docs[app.here.0].id.clone(), app.docs[app.here.0].parts[app.here.1].id.clone());
    assert_eq!(at(&app), ("getting-started".to_string(), "requirements".to_string()));
    app.update(Msg::Go("ring".into(), Some("opening-the-menu".into())));
    app.restyle(false);
    assert_eq!(at(&app), ("ring".to_string(), "top".to_string()));
    assert_eq!(app.docs.iter().find(|d| d.id == "ring").unwrap().title, "The ring");
    app.restyle(false);
    assert!(!app.bar);
}
